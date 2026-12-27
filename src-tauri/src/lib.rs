use tauri::Manager;

pub mod backups;
pub mod commands;
pub mod database;
pub mod errors;
pub mod gh;
pub mod github;
pub mod integrations;
pub mod links;
pub mod logging;
pub mod models;
pub mod notion;
pub mod process;
pub mod secrets;
pub mod state;
pub mod team;
#[cfg(test)]
pub(crate) mod testing;
pub mod workspaces;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[expect(
    clippy::expect_used,
    reason = "the application cannot continue if Tauri does not start"
)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // Restores the window's size, position, and maximized or fullscreen state as it was when todai was last closed
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            logging::init(&app.path().app_log_dir()?)?;
            log::info!("Starting todai v{}", app.package_info().version);

            // Its titlebar being transparent, the window's background shows through it: the side panel's, so that the
            // panel reads as running up to the window's top edge
            #[cfg(target_os = "macos")]
            if let Some(window) = app.get_webview_window("main") {
                use objc2_app_kit::{NSColor, NSWindow};

                let ns_window = window.ns_window()?;
                // SAFETY: a valid `NSWindow` pointer for as long as the window lives, and setup runs on the main thread
                #[expect(unsafe_code, reason = "AppKit gives the window only as a raw pointer")]
                let ns_window = unsafe { &*ns_window.cast::<NSWindow>() };
                // The side panel's surface, `color-mix(in oklab, slate-900 55%, slate-950)`, as sRGB
                let side_panel_bg_color = NSColor::colorWithSRGBRed_green_blue_alpha(
                    7.0 / 255.0,
                    15.0 / 255.0,
                    34.0 / 255.0,
                    1.0,
                );
                ns_window.setBackgroundColor(Some(&side_panel_bg_color));
            }

            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let app_db_path = data_dir.join(workspaces::APP_DATABASE_FILE_NAME);
            log::info!("Opening app database {}", app_db_path.display());
            let app_db = database::open(app_db_path, &database::APP)?;

            // If there is none or it cannot be opened, the frontend lets the user create or pick one. Backed up before
            // being migrated, if needed, then daily.
            let backups_dir = data_dir.join(backups::BACKUPS_DIR_NAME);
            let now = jiff::ZonedDateTime::now();
            let db = workspaces::open_active(&app_db, now.timestamp().as_second(), |entry| {
                backups::open_workspace(&app_db, &backups_dir, entry, &now)
            })?;
            app.manage(state::AppState::new(app_db, db, backups_dir));
            app.manage(gh::GhFinder::default());
            app.manage(github::GitHub::new()?);
            app.manage(notion::Notion::new()?);
            app.manage(secrets::Keychain::new(notion::KEYCHAIN_SERVICE));
            app.manage(commands::ticket_sync::LastReadTickets::default());
            app.manage(commands::ticket_sync::LastReadSprint::default());
            commands::backups::spawn_daily_backups(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::tickets::list_tickets,
            commands::tickets::list_tickets_by_ids,
            commands::tickets::list_tickets_between,
            commands::tickets::list_ticket_months,
            commands::tickets::create_ticket,
            commands::tickets::create_ticket_from_link,
            commands::tickets::toggle_ticket,
            commands::tickets::update_ticket,
            commands::tickets::move_tickets,
            commands::tickets::move_tickets_to_sprint,
            commands::tickets::move_tickets_to_chantier,
            commands::tickets::list_matching_tickets,
            commands::tickets::refuse_matching_tickets,
            commands::tickets::reorder_ticket,
            commands::tickets::set_ticket_estimate,
            commands::tickets::set_ticket_description,
            commands::tickets::delete_ticket,
            commands::tickets::restore_ticket,
            commands::tags::list_tags,
            commands::tags::create_tag,
            commands::tags::update_tag,
            commands::tags::delete_tag,
            commands::tags::set_ticket_tags,
            commands::planning::list_sprints,
            commands::planning::create_sprint,
            commands::planning::update_sprint,
            commands::planning::delete_sprint,
            commands::planning::list_chantiers,
            commands::planning::create_chantier,
            commands::planning::update_chantier,
            commands::planning::toggle_chantier,
            commands::planning::delete_chantier,
            commands::chantiers::get_notion_database,
            commands::chantiers::find_notion_databases,
            commands::chantiers::get_notion_database_columns,
            commands::chantiers::set_notion_database,
            commands::chantiers::stop_notion_database,
            commands::chantiers::list_notion_chantiers,
            commands::chantiers::import_notion_chantiers,
            commands::chantiers::link_chantier,
            commands::chantiers::unlink_chantier,
            commands::chantiers::keep_added_chantiers,
            commands::chantiers::dismiss_added_chantiers,
            commands::ticket_sync::get_ticket_setup_choices,
            commands::ticket_sync::set_ticket_setup,
            commands::ticket_sync::read_sprint_teams,
            commands::ticket_sync::read_tickets_to_sync,
            commands::ticket_sync::start_ticket_sync,
            commands::ticket_sync::count_ticket_sync_stop,
            commands::ticket_sync::stop_ticket_sync,
            commands::ticket_sync::restore_synced_tickets,
            commands::ticket_refresh::get_ticket_sync,
            commands::ticket_statuses::get_ticket_statuses,
            commands::ticket_statuses::arrange_ticket_statuses,
            commands::bulk_edit::get_bulk_edit,
            commands::bulk_edit::set_bulk_edit,
            commands::bulk_edit::change_notion_ticket,
            commands::sprint_change::get_sprint_column,
            commands::sprint_change::preview_sprint_change,
            commands::ticket_refresh::refresh_synced_tickets,
            commands::chantier_refresh::refresh_chantiers,
            commands::sprints::get_sprint_setup_choices,
            commands::sprints::preview_notion_sprints,
            commands::sprints::set_notion_sprints,
            commands::sprints::stop_notion_sprints,
            commands::sprints::keep_sprint,
            commands::sprints::refresh_sprints,
            commands::sprint_offers::list_sprint_offers,
            commands::sprint_offers::refuse_sprint_offer,
            commands::sprint_offers::list_left_tickets,
            commands::chantier_refresh::dismiss_notion_suggestions,
            commands::recap::get_recap_people,
            commands::recap::list_ticket_people,
            commands::recap::list_recap_tickets,
            commands::recap::list_people_tickets,
            commands::recap::add_recap_person,
            commands::recap::remove_recap_person,
            commands::recap::move_recap_person,
            commands::recap::set_recap_member,
            commands::links::parse_link,
            commands::links::add_ticket_links,
            commands::links::remove_ticket_link,
            commands::link_statuses::refresh_links,
            commands::link_statuses::refresh_link,
            commands::link_statuses::preview_link,
            commands::notes::get_note,
            commands::notes::list_notes_between,
            commands::notes::list_team_notes_between,
            commands::notes::list_note_months,
            commands::notes::save_note,
            commands::notes::set_note_shared,
            commands::notes::is_note_published,
            commands::palette::search_palette,
            commands::planning_chart::get_planning_chart,
            commands::search::search_calendar,
            commands::workspaces::list_workspaces,
            commands::workspaces::get_active_workspace,
            commands::workspaces::create_workspace,
            commands::workspaces::import_workspace,
            commands::workspaces::switch_to_workspace,
            commands::workspaces::rename_workspace,
            commands::workspaces::remove_workspace,
            commands::backups::list_workspace_backups,
            commands::backups::create_workspace_backup,
            commands::backups::delete_workspace_backup,
            commands::backups::export_workspace,
            commands::backups::open_workspace_backups_folder,
            commands::backups::restore_workspace_backup,
            commands::backups::restore_workspace_backup_as_new,
            commands::backups::set_workspace_auto_backup,
            commands::github::get_gh_status,
            commands::github::connect_github,
            commands::github::disconnect_github,
            commands::github::get_github_api_status,
            commands::github::set_workspace_links_behaviors,
            commands::notion::connect_notion,
            commands::notion::disconnect_notion,
            commands::notion::get_notion_api_status,
            commands::notion::list_notion_done_rules,
            commands::notion::set_notion_done_rule,
            commands::notion::delete_notion_done_rule,
            commands::notion::get_notion_columns,
            commands::team::get_team,
            commands::team::list_team_members,
            commands::team::get_shared_scope,
            commands::team::check_team_repository,
            commands::team::create_team,
            commands::team::join_team,
            commands::team::move_team,
            commands::team::confirm_team_account,
            commands::team::leave_team,
            commands::team::get_sync_status,
            commands::team::pull_team,
            commands::team::preview_push,
            commands::team::push_team,
            commands::team::list_team_conflicts,
            commands::team::resolve_team_conflict,
            commands::team::discard_team_changes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
