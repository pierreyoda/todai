//! Which date column of the database of the tickets tells when they got each status. No network, no database.

use std::collections::HashMap;

use super::snapshot::NotionOptionValue;
use crate::team::files::NotionName;

/// The word that the names of these columns have besides the one of their status.
const DATE_WORD: &str = "date";

/// The IDs of the columns that `statuses` have by their names, by the ID of the status: the one named the same, whatever
/// "date" and the accents, else the one whose name ends the one of the status. A column that suits several statuses is of
/// the only one that is almost done, or of none: no date is better than a wrong one.
pub fn by_name<'a>(
    statuses: &[(&'a NotionOptionValue, bool)],
    columns: &'a [NotionName],
) -> HashMap<&'a str, &'a str> {
    let names: Vec<Vec<String>> = statuses.iter().map(|(it, _)| words(&it.name)).collect();
    let mut found = HashMap::new();
    let mut others = Vec::new();
    let mut give = |column: &'a NotionName, suits: &dyn Fn(&[String]) -> bool| {
        let suited: Vec<&(&NotionOptionValue, bool)> = statuses
            .iter()
            .zip(&names)
            .filter(|((status, _), name)| !found.contains_key(&*status.id) && suits(name))
            .map(|(status, _)| status)
            .collect();
        let almost_done: Vec<_> = suited.iter().filter(|(_, is_almost)| *is_almost).collect();
        match (&suited[..], &almost_done[..]) {
            ([(status, _)], _) | (_, [(status, _)]) => {
                found.insert(&*status.id, &*column.id);
            }
            _ => {}
        }
    };
    for column in columns {
        let name: Vec<String> = words(&column.name)
            .into_iter()
            .filter(|word| word != DATE_WORD)
            .collect();
        if name.is_empty() {
            continue;
        }
        if names.contains(&name) {
            give(column, &|status| status == name);
        } else {
            others.push((column, name));
        }
    }
    for (column, name) in &others {
        give(column, &|status| status.ends_with(name));
    }
    found
}

/// The words of `name`, without their case and accents.
fn words(name: &str) -> Vec<String> {
    let plain: String = name.to_lowercase().chars().map(without_accent).collect();
    let words = plain.split(|c: char| !c.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .map(String::from)
        .collect()
}

fn without_accent(letter: char) -> char {
    match letter {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        _ => letter,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The columns of the statuses, by their names: those almost done have a `*`.
    fn found(statuses: &[&str], columns: &[&str]) -> Vec<(String, String)> {
        let options: Vec<(NotionOptionValue, bool)> = statuses
            .iter()
            .map(|name| {
                let bare = name.trim_end_matches('*');
                let option = NotionOptionValue {
                    id: bare.into(),
                    name: bare.into(),
                    color: "default".into(),
                };
                (option, bare != *name)
            })
            .collect();
        let statuses: Vec<_> = options.iter().map(|(it, almost)| (it, *almost)).collect();
        let columns: Vec<NotionName> = columns
            .iter()
            .map(|name| NotionName {
                id: name.to_string(),
                name: name.to_string(),
            })
            .collect();
        let found = by_name(&statuses, &columns);
        let mut found: Vec<_> = found
            .into_iter()
            .map(|(status, column)| (status.to_string(), column.to_string()))
            .collect();
        found.sort();
        found
    }

    fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        let pairs = pairs.iter();
        pairs.map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_status_has_the_column_of_its_name() {
        assert_eq!(
            found(
                &["PROD", "PROD KO", "Terminé ✅", "To do"],
                &["Date PROD", "Due", "date termine", "Date"]
            ),
            pairs(&[("PROD", "Date PROD"), ("Terminé ✅", "date termine")])
        );
    }

    #[test]
    fn a_name_can_end_the_one_of_its_status() {
        assert_eq!(
            found(
                &[
                    "In review",
                    "On hold in progress",
                    "In progress",
                    "Reviewed"
                ],
                &["Date review", "Date in progress", "Date hold"]
            ),
            pairs(&[
                ("In progress", "Date in progress"),
                ("In review", "Date review")
            ])
        );
    }

    #[test]
    fn a_column_that_suits_several_statuses_is_of_the_almost_done_one() {
        let columns = ["Date CHECK"];
        assert_eq!(
            found(&["DEV CHECK", "PREPROD CHECK*"], &columns),
            pairs(&[("PREPROD CHECK", "Date CHECK")])
        );
        assert_eq!(found(&["DEV CHECK", "PREPROD CHECK"], &columns), []);
        assert_eq!(found(&["DEV CHECK*", "PREPROD CHECK*"], &columns), []);
    }

    #[test]
    fn a_status_has_a_single_column() {
        assert_eq!(
            found(&["PROD", "OLD PROD"], &["Date PROD", "Prod (date)"]),
            pairs(&[("PROD", "Date PROD")])
        );
    }
}
