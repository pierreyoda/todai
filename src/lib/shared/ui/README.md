# todai component catalog

This catalog lists all the shared components of the application, from the atoms to the page wrappers.
The file [`STYLE_GUIDE.md`](../../../../STYLE_GUIDE.md) gives the visual rules.

The catalog is complete on purpose. It contains components without a current use, to prepare the future features.

## 1. The placement rule

**Outside `src/lib/shared/ui/`, a class only gives the placement of an element.**
The appearance always comes from a shared component and its props.

### 1.1 Permitted classes

| Group                     | Classes                                                                                                                             |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Display                   | `flex`, `inline-flex`, `grid`, `inline-grid`, `block`, `inline-block`, `contents`, `hidden`                                         |
| Direction and order       | `flex-row`, `flex-col`, `flex-wrap`, `order-*`                                                                                      |
| Alignment                 | `justify-*`, `items-*`, `self-*`, `content-*`, `place-*`                                                                            |
| Grid                      | `grid-cols-*`, `grid-rows-*`, `col-span-*`, `row-span-*`, `col-start-*`, `row-start-*`, `auto-cols-*`, `auto-rows-*`                |
| Distance between elements | `gap-*`, `m*-*`                                                                                                                     |
| Flexibility               | `flex-1`, `flex-none`, `grow`, `shrink-*`, `basis-*`                                                                                |
| Size                      | `w-*`, `h-*`, `size-*`, `min-*`, `max-*`, `aspect-*`                                                                                |
| Position                  | `relative`, `absolute`, `fixed`, `sticky`, `inset-*`, `top-*`, `right-*`, `bottom-*`, `left-*`, `isolate`, `z-raised`, `z-floating` |
| Overflow                  | `overflow-*`                                                                                                                        |

A container variant (`@container`, `@lg:`) is permitted before these classes. A state variant (`hover:`, `focus:`) is not.

### 1.2 Forbidden outside `shared/ui/`

| Forbidden                                                                                | Use instead                                                   |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| Color, background, border, ring, shadow, radius, opacity                                 | The props `variant`, `tone`, and `level`                      |
| Font, size, weight, alignment, or truncation of a text                                   | `Text`, `Heading`, `Code`                                     |
| Padding (`p-*`)                                                                          | The prop `padding` of `Page`, `Section`, `Card`, or `Surface` |
| Cursor, focus, hover, transition, animation                                              | `Pressable`, `Reveal`, or the component itself                |
| A `<style>` block                                                                        | Placement classes in the markup                               |
| `<button>`, `<a>`, `<input>`, `<textarea>`, `<select>`, `<label>`, `<table>`, `<dialog>` | The corresponding component                                   |
| `<h1>` to `<h6>`, `<p>`, `<strong>`, `<em>`, `<code>`, `<kbd>`, `<time>`, `<dl>`         | `Heading`, `Text`, `Code`, `Kbd`, `DescriptionList`           |
| `<svg>`                                                                                  | A component in a folder `icons/`                              |

Structure elements stay permitted: `div`, `span`, `main`, `section`, `article`, `aside`, `header`, `footer`, `nav`, `form`, `ul`, `ol`, and `li`.

The attribute `style:` is permitted for a placement property that comes from data, for example the position of a bar.
It is also permitted for a custom property that contains a user color, for example `style:--tag-color`.

**There is no list of permanent exceptions.** If a screen needs a new appearance, add a prop or a component to `shared/ui/`.

## 2. Common rules

### 2.1 Levels

| Level    | Folder in `src/lib/shared/ui/` | Definition                                      | Can import                            |
| -------- | ------------------------------ | ----------------------------------------------- | ------------------------------------- |
| Behavior | `behaviors/`                   | Code without appearance, applied to an element  | Nothing of `ui/`                      |
| Atom     | `atoms/`, `icons/`             | One element that cannot be divided              | Behaviors, other atoms                |
| Wrapper  | `wrappers/`                    | A structure that receives content               | Behaviors, atoms, other wrappers      |
| Molecule | `molecules/`                   | Some atoms with one function                    | All the levels above, other molecules |
| Organism | `organisms/`                   | A complete part of a screen, with its own logic | All the levels above, other organisms |

An import between two components of the same level cannot make a cycle.
The components outside `shared/ui/` can use all the levels.

### 2.2 Common props

| Prop                                         | Values                                                      | Meaning                                                |
| -------------------------------------------- | ----------------------------------------------------------- | ------------------------------------------------------ |
| `variant`                                    | Depends on the component                                    | The intention or the style                             |
| `size`                                       | `xs`, `sm`, `md`, `lg`                                      | The size. The default is `md`                          |
| `tone`                                       | `neutral`, `accent`, `info`, `success`, `warning`, `danger` | The meaning of the color                               |
| `hue`                                        | The `hue-*` colors: nine of Notion, and six for the persons | A category without a meaning. It replaces `tone`       |
| `color`                                      | A value from the data of the user                           | The color of a tag or a label. Never a design decision |
| `gap`, `padding`                             | `none`, `xs` (4), `sm` (8), `md` (12), `lg` (16), `xl` (24) | A distance in pixels                                   |
| `disabled`, `pending`, `invalid`, `selected` | Boolean                                                     | The state                                              |
| `class`                                      | Placement classes only                                      | The placement in the parent                            |

- No component accepts a palette color, a size in pixels, or a class that changes its appearance.
- Each component sends the native attributes (`aria-*`, `id`, `data-*`) to its main element.
- Each interactive component has the states default, hover, active, focus, and disabled. The tables only give the other states.
- `Pressable` gives these five states to all the components that a user can press.
- No component contains a text in a fixed language, except as the default value of a prop.

### 2.3 Status

| Status  | Meaning                                                                                        |
| ------- | ---------------------------------------------------------------------------------------------- |
| Current | It exists. It changes only its internal styles                                                 |
| Changed | It exists. Its API or its name changes                                                         |
| New     | It does not exist. The migration needs it                                                      |
| Future  | It does not exist, and no current screen needs it. We create it to prepare the future features |

### 2.4 Keyboard

**Each action of a component is possible with the keyboard only.** A shared component without its keys is not complete.
The keys follow the patterns of the [ARIA Authoring Practices Guide](https://www.w3.org/WAI/ARIA/apg/patterns/) (APG).

| Components                                                                           | Keys                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Pressable`, `Button`, `IconButton`, `CopyButton`, `ToggleButton`, `SidebarToggle`   | Enter or Space activates                                                                                                                                                                                                |
| `ConfirmButton`                                                                      | Enter or Space asks to confirm, then does the action. Escape or Tab gives up                                                                                                                                            |
| `Link`, `NavItem`, `Breadcrumbs`, and each component with `href`                     | Enter opens. Without `href`, Enter or Space activates a `NavItem`                                                                                                                                                       |
| `Checkbox`, `Switch`, and their fields                                               | Space changes the value                                                                                                                                                                                                 |
| `Radio`, `FieldRadio`, `SegmentedControl`, `Swatch`, `FieldColor`                    | Tab enters the group. The arrows change the value                                                                                                                                                                       |
| `Slider`, `FieldSlider`                                                              | The arrows change the value by one step. Home and End go to the limits                                                                                                                                                  |
| `FieldNumber`, `FieldTime`, `FieldDuration`                                          | Text input. The up and down arrows change the value by one step, Page Up and Page Down by ten steps                                                                                                                     |
| `Input`, `TextArea`, and their fields                                                | Text input. Tab leaves the field, also in a `TextArea`. In the Markdown editor, Tab indents and Escape leaves                                                                                                           |
| `Select`, `FieldSelect`, `FieldCombobox`                                             | The down arrow opens. The arrows move, Enter selects, Escape closes                                                                                                                                                     |
| `FieldTokens`                                                                        | The keys of `FieldCombobox`. Backspace in the empty field removes the last value                                                                                                                                        |
| `FieldFile`                                                                          | The path accepts text input. The button opens the system dialog                                                                                                                                                         |
| `FieldDate`, `FieldDateRange`, `Calendar`, `CalendarCell`                            | The arrows move by one day or one week. Home and End go to the ends of the week. Page Up and Page Down change the month, or the year with Shift. Enter or Space selects                                                 |
| `SearchField`                                                                        | Escape clears the text                                                                                                                                                                                                  |
| `EditableText`                                                                       | Enter starts the change and saves it. Escape cancels it. Shift and Enter add a line if `multiline`                                                                                                                      |
| `Chip`                                                                               | Enter opens. If it has the focus, Delete or Backspace removes it                                                                                                                                                        |
| `Collapse`, `SidebarSection`                                                         | Enter or Space opens and closes                                                                                                                                                                                         |
| `Tabs`                                                                               | Tab enters the list. The left and right arrows change the tab. Home and End go to the limits                                                                                                                            |
| `Toolbar`, `ButtonGroup`                                                             | Tab moves between the buttons                                                                                                                                                                                           |
| `ActionBar`                                                                          | Tab moves between the actions. Escape clears the selection                                                                                                                                                              |
| `ChartLegend`                                                                        | Tab moves between the items. The focus highlights the item in the chart                                                                                                                                                 |
| `LineChart`                                                                          | The left and right arrows move between the values and show their details. Home and End go to the limits. Escape hides the details                                                                                       |
| `DotPlot`                                                                            | Tab enters the chart. The arrows move between the dots, Home and End go to the limits. Enter opens the element, or the list of a dot with some elements                                                                 |
| `Dropdown` and its parts, `DropdownSelect`, `SplitButton`, `contextMenu`             | The arrows move, Enter activates. The right arrow opens a submenu and the left arrow closes it. Escape closes. A letter goes to the next item that starts with it. Shift and F10, or the menu key, opens a context menu |
| `Popover`, `HoverCard`                                                               | Enter or Space on the trigger opens. Tab enters the content. Escape closes                                                                                                                                              |
| `tooltip`                                                                            | The focus shows it. Escape hides it                                                                                                                                                                                     |
| `Modal`, `ConfirmDialog`, `UnsavedLeaveModal`, `Drawer`                              | Tab stays in the element. Escape closes, or asks for a confirmation                                                                                                                                                     |
| `Banner`, `ErrorBanner`, `InlineMessage`                                             | Tab goes to the actions. A new message does not take the focus                                                                                                                                                          |
| `Toaster`, `Toast`                                                                   | F6 goes to the last message, and F6 or Escape goes back. The message stays while it has the focus                                                                                                                       |
| `Table`                                                                              | Tab goes to the actions. Enter on a title changes the sort                                                                                                                                                              |
| `List`, `ListItem`                                                                   | Tab goes to the row and its actions. Enter opens the row. The actions appear when the row has the focus                                                                                                                 |
| `SortableList`, `Draggable`, `DropZone`, `KanbanBoard`, `KanbanColumn`, `KanbanCard` | Space takes the element. The arrows move it, and on a board left and right change the column. Space puts it, and Escape cancels. In a `SortableList`, Alt with an arrow moves the element immediately                   |
| `TreeList`                                                                           | The up and down arrows move. The right arrow opens and the left arrow closes. Home and End go to the limits. Enter selects                                                                                              |
| `Timeline`, `TimelineBar`, `TimelineMarker`                                          | The arrows move between the tasks. Home and End go to the first and last tasks. Enter opens. A future specification of the Gantt mode defines the change of a date                                                      |
| `SplitPane`, `resize`                                                                | The arrows change the size of the parts, if the user can change it. Home and End go to the limits                                                                                                                       |
| `Code` with `block`                                                                  | If it is too long, it receives the focus. The left and right arrows, Home, and End scroll it                                                                                                                            |
| `ScrollArea`                                                                         | If the content has no control, the area receives the focus. The arrows scroll it                                                                                                                                        |
| `Pagination`, `Form`, `FilterBar`, `Wizard`                                          | Tab moves between the controls. Enter in a text field sends the form                                                                                                                                                    |
| `CommandPalette`                                                                     | Text input. The up and down arrows move, Enter opens. Command and Enter open in the other way. Escape closes                                                                                                            |

Rules for all the components:

- The other components are not interactive. They never receive the focus.
- Do not use a `tabindex` larger than zero. The order of the focus is the order of the content.
- A key does nothing during an input method composition, for example for Japanese.
- The preview page `/design-system` of `pnpm dev` shows each component in its states, with a search (`⌘F`).
- The tables of the preview page show the keys of each interactive component.

## 3. Behaviors

| Name           | Status  | Function                                                                  |
| -------------- | ------- | ------------------------------------------------------------------------- |
| `tooltip`      | Current | Shows a short text at the hover or the focus of an element                |
| `contextMenu`  | Current | Opens a menu with a right click or the keyboard                           |
| `hoverPopover` | Current | Opens a panel after a hover, and keeps it open while the pointer is in it |
| `positioning`  | Current | Calculates the position of a floating element in the window               |
| `menu`         | Current | Moves the focus in a menu with the keyboard                               |
| `typeahead`    | New     | Finds the next item that starts with the typed letters                    |
| `combobox`     | New     | Moves in the list of a field with the keyboard. The field keeps the focus |
| `options`      | New     | Searches the options of a field                                           |
| `keepFocus`    | New     | Gives the focus to the next item when the item that has it goes away      |
| `overlays`     | New     | Tells if a modal, a menu, or a popover is open                            |
| `rovingFocus`  | New     | Moves the focus with the arrow keys in tabs, segments, and grids          |
| `shortcut`     | New     | Connects a keyboard shortcut to an action                                 |
| `dragAndDrop`  | New     | Connects the current drag library to `Draggable` and `DropZone`           |
| `animateMoves` | New     | Moves the items of a list to their new places, and shows the new ones     |
| `reveal`       | New     | Scrolls to an element, gives it the focus, and highlights it for a moment |
| `resize`       | Future  | Changes the size of an element with the pointer or the keyboard           |
| `virtualize`   | Future  | Shows only the visible part of a long list                                |

## 4. Atoms

### 4.1 Text

| Component        | Status  | Main props                                                                                                                                                                                           | Use                                                                                                              |
| ---------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `Text`           | New     | `as`: `p`, `span`, `strong`, `em`, `time`. `size`: `caption`, `small`, `body`, `control`. `level`: `strong`, `default`, `muted`. `tone`, `weight`, `align`, `truncate`, `lines`, `tabular`, `struck` | All text that is not a title                                                                                     |
| `Heading`        | New     | `level`: 1 to 6. `size`: `caption`, `control`, `title`, `heading`. `truncate`                                                                                                                        | Titles. The semantic level and the visual size are independent                                                   |
| `Code`           | New     | `block`, `wrap`                                                                                                                                                                                      | Code, file paths, technical values. A long `block` scrolls sideways. With `wrap`, a line breaks at each position |
| `Kbd`            | New     | `keys`: a text, or a list for a sequence                                                                                                                                                             | A key or a shortcut                                                                                              |
| `Highlight`      | Changed | `text` and `query`, or `parts` if the search already gives them                                                                                                                                      | Text that shows the result of a search. Current name: `HighlightedText`                                          |
| `Link`           | New     | `href`, `external`, `tone`: `accent`, `neutral`. `size`                                                                                                                                              | A link in or near a text                                                                                         |
| `Label`          | New     | `for`, `required`, `hidden`                                                                                                                                                                          | The label of a control                                                                                           |
| `VisuallyHidden` | New     | None                                                                                                                                                                                                 | Text for screen readers only                                                                                     |

### 4.2 Actions

| Component    | Status  | Main props                                                                                                                                  | Other states     | Use                                                              |
| ------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ---------------------------------------------------------------- |
| `Pressable`  | New     | `href`, `shape`: `row`, `card`, `pill`, `bare`. `selected`                                                                                  | Selected         | The base of each composite control: a complete row, card, or day |
| `Button`     | Changed | `variant`: `primary`, `secondary`, `ghost`, `danger`. `tone`: `neutral`, `danger`. `size`, `icon`, `iconEnd`, `href`, `external`, `pending` | Pending          | Each standard action. With `href`, it is a link                  |
| `IconButton` | New     | `icon`, `label` (mandatory), `hint`, `variant`: `ghost`, `secondary`, `danger`. `tone` (of its icon), `size`, `pressed`, `pending`, `href`  | Pressed, pending | An action with only an icon                                      |

### 4.3 Controls without a label

A field of section 5.1 always contains these controls. Use them alone only with a `Label` or an `aria-label`.

| Component  | Status | Main props                                                                                                                                                                                         | Other states                      |
| ---------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| `Input`    | New    | `type`, `size`, `leading`, `trailing`, `mono`, `invalid`                                                                                                                                           | Empty, filled, invalid, read-only |
| `TextArea` | New    | `rows`, `mono`, `fill`, `autoGrow`, `invalid`                                                                                                                                                      | Empty, filled, invalid, read-only |
| `Checkbox` | New    | `checked`, `indeterminate`, `shape`: `square`, `round`. `tone`: `accent`, `danger`. `invalid`, `discreet` (hidden until it is checked or has the focus), `reach`: `md`, `lg` (a larger click area) | Checked, indeterminate, invalid   |
| `Radio`    | New    | `name`, `group`, `value`, `invalid`                                                                                                                                                                | Selected, invalid                 |
| `Select`   | New    | `options`, `placeholder`, `size`, `invalid`                                                                                                                                                        | Open, invalid                     |
| `Switch`   | New    | `checked`, `onToggle`, `pending`, `size`: `sm`, `md`                                                                                                                                               | On, off, pending                  |
| `Slider`   | Future | `min`, `max`, `step`, `value`                                                                                                                                                                      | Dragged                           |

### 4.4 State and progress

| Component      | Status | Main props                                                                                                                            | Use                                                                                                                                                                                                                                                              |
| -------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Badge`        | New    | `tone` or `hue`, `variant`: `tinted`, `outline`, `solid`, `plain`. `size`: `sm`, `md`. `dot`, `icon`, `truncate`                      | A state in one or two words. `plain` has only the color of its text                                                                                                                                                                                              |
| `Count`        | New    | `value`, `max`, `variant`: `plain`, `tinted`. `tone`, `level`, `label`                                                                | A number in a menu, a column, or a title                                                                                                                                                                                                                         |
| `Dot`          | New    | `tone`, `hue`, or `color`. `size`: `sm`, `md`. `pulse`                                                                                | A small mark. `color` is for user data                                                                                                                                                                                                                           |
| `Spinner`      | New    | `size`, `tone`, `label`                                                                                                               | A short wait                                                                                                                                                                                                                                                     |
| `ProgressBar`  | New    | `value`, `max`, or `parts`. `aside`, `tone` or `color`, `spot`, `active`, `hoverable`, `size`: `sm` (4), `md` (6), `lg` (16). `label` | A known progress, for example the tasks of a ticket. `parts` shows the states of many tickets, and `spot` lights one of them. `aside` is what the total leaves out, for example the cancelled tickets. `ProgressBarPart` is the key of a part, next to its words |
| `ProgressRing` | New    | `value`, `max`, `tone`, or `parts`, or `segments`. `ghost`, `size`, `label`                                                           | A known progress in a small space, for example the checks of a pull request. `parts` are those of a `ProgressBar`. `ghost` is the percentage that the total leaves out                                                                                           |
| `Skeleton`     | New    | `shape`: `text`, `dot`, `block`. `width` in percent, `still`                                                                          | The place of a content that loads                                                                                                                                                                                                                                |

### 4.5 Image and surface

| Component  | Status  | Main props                                                                                                               | Use                                                                       |
| ---------- | ------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `Icon`     | New     | `size`: `xs` (12), `sm` (16), `md` (20), `lg` (24), `xl` (48). `tone`, `label`                                           | Contains an icon of the folder `icons/`, or the logo of a domain          |
| `icons/*`  | Current | None                                                                                                                     | The icon drawings.    They have no color and no size                      |
| `IconTile` | New     | `icon`, `tone`, `shape`: `square`, `circle`. `size`, `badge`, `label`                                                    | An icon on a tinted surface: logos, tips, empty screens                   |
| `Avatar`   | New     | `name` (`null` for nobody), `image`, `shape`: `circle`, `square`. `size`, `hue`, `tone`, `label`, `highlighted`, `faded` | A workspace or a person                                                   |
| `Swatch`   | Changed | `name`, `color`, `label`, `selected`, `size`: `sm`, `md`. `onchange`                                                     | One color to select, as a radio button. Current name: `PickableColor`     |
| `Divider`  | New     | `orientation`, `strength`: `subtle`, `default`. `label`                                                                  | A line between two contents                                               |
| `Surface`  | New     | `level`: `flat`, `overlay`, `modal`, `panel`. `radius`, `padding`, `tone`                                                | The base of `Card`, `Popover`, and `Modal`. Prefer these three components |

## 5. Molecules

### 5.1 Fields

`Field` is the base of all fields. It connects the label, the hint, and the error to the control for screen readers.
It gives the attributes of the control to its snippet `children`. Put them on the control: `<Input {...control} />`.

Three parts have no other use: `FieldNotes` (the hint and the error), `FieldOption` (a control before its label), and `FieldTyped`
(a text that stands for a number).

| Component       | Status  | Main props, in addition to those of `Field`                                                | Use                                                                             |
| --------------- | ------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| `Field`         | New     | `label`, `hideLabel`, `hint`, `error`, `required`, `orientation`: `vertical`, `horizontal` | The structure around one control                                                |
| `FieldSet`      | New     | `legend`, `hideLegend`, `hint`, `error`, `required`, `disabled`, `gap`                     | A group of fields or choices                                                    |
| `FieldText`     | Changed | `type`, `size`, `leading`, `trailing`, `mono`                                              | Short text                                                                      |
| `FieldTextArea` | Changed | `rows`, `mono`, `fill`, `autoGrow`                                                         | Long text                                                                       |
| `FieldCheckbox` | Changed | `description`, `indeterminate`, `tone`, `shape`                                            | One option that is on or off                                                    |
| `FieldRadio`    | New     | `options`, `onchange`, `trailing`, `variant`: `plain`, `card`                              | One choice in a small list                                                      |
| `FieldSelect`   | Changed | `options`, `placeholder`                                                                   | One choice in a list of known values                                            |
| `FieldSecret`   | New     | `revealable`, `revealed`                                                                   | A token or a password. The value is hidden                                      |
| `FieldFile`     | New     | `mode`: `open`, `save`, `folder`. `onBrowse`, `browsing`                                   | A path. The parent opens the system dialog and returns the path                 |
| `FieldColor`    | Changed | `presets`                                                                                  | A group of `Swatch`, for example the color of a tag. Current name: `ColorField` |
| `FieldNumber`   | Future  | `min`, `max`, `step`, `unit`                                                               | A number                                                                        |
| `FieldTime`     | Future  | `step`                                                                                     | A time of the day                                                               |
| `FieldDuration` | Future  | `units`, `hoursPerDay`, `max`, `step`                                                      | A duration, for example an estimate                                             |
| `FieldSwitch`   | Changed | `description`, `onToggle`, `pending`, `size`                                               | A setting that applies immediately. Current name: `Switch`                      |
| `FieldSlider`   | Future  | `min`, `max`, `step`, `showValue`, `format`                                                | An approximate value                                                            |
| `SearchField`   | Changed | `shortcut`, `pending`, `size`                                                              | A search, with a clear button                                                   |
| `EditableText`  | Changed | `value`, `multiline`, `onCommit`, `editing`, `size`, `level`, `weight`                     | A text that becomes a field after a click                                       |

### 5.2 Actions

| Component          | Status  | Main props                                                                                                       | Use                                                 |
| ------------------ | ------- | ---------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| `ButtonGroup`      | New     | `attached`, `align`: `start`, `center`, `end`, `between`. `stacked`, `label`                                     | The actions of a form, a card, or a modal           |
| `ConfirmButton`    | Changed | The props of `Button`, and `confirmLabel`                                                                        | An action that needs a second click                 |
| `SegmentedControl` | Changed | `options` (with `icon`, `title`, `disabled`), `value`, `onPick`, `label`, `size`: `sm`, `md`. `disabled`         | A small number of views or values, always visible   |
| `CopyButton`       | Changed | `value`, `label`, `size`, `disabled`                                                                             | Copies a value and confirms it                      |
| `PersonToggle`     | New     | `name` (`null` for nobody), `label`, `detail`, `value`, `hue`, `tone`, `highlighted`, `sign`, `pressed`, `faded` | A person to choose, with their progress around them |
| `ToggleButton`     | Future  | `pressed`, `onToggle`, `icon`, `size`                                                                            | An option of a toolbar                              |

### 5.3 Information

| Component         | Status  | Main props                                                                                                                                              | Use                                                                   |
| ----------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `Chip`            | New     | `label`, `detail`, `icon`, `leading`, `trailing`, `tone` or `color`, `href`, `external`, `onclick`, `onRemove`, `selected`, `muted`, `size`: `sm`, `md` | An object in a compact form: a link, a filter                         |
| `AvatarStack`     | New     | `people` (each with `name`, `hue`, `tone`, `highlighted`, `faded`), `max`                                                                               | Who works on something: the first ones, then the number of the others |
| `TagLabel`        | New     | `name`, `color`, `variant`: `plain`, `tinted`. `size`, `level`, `struck`                                                                                | A dot and a name. The color never applies to the text                 |
| `InlineMessage`   | New     | `tone`: `info`, `success`, `warning`, `danger`. `title`, `action`, `variant`: `tinted`, `plain`                                                         | A message near its cause                                              |
| `SaveStatus`      | Current | `status`: `idle`, `pending`, `saving`, `error`. `savedAt`                                                                                               | The result of an automatic save                                       |
| `ShortcutHint`    | New     | `label`, `keys`                                                                                                                                         | A shortcut with its action                                            |
| `DescriptionList` | New     | `items`, `orientation`: `horizontal`, `vertical`, `inline`. `labelWidth`, `divided`, `mono`                                                             | Pairs of a name and a value                                           |
| `StatusLine`      | New     | `icon`, `tone`, `items`, `separator`: `dot`, `space`. `updatedAt`, `updatedLabel`, `pendingLabel`, `leading`, `actions`, `size`                         | A row of short facts: counters, dates, progress                       |
| `Steps`           | New     | `items`, `numbered`                                                                                                                                     | The instructions of a setup                                           |
| `Collapse`        | Changed | `open`, `onToggle`, `heading`, `summary`, `level`, `size`: `caption`, `small`, `control`. `actions`                                                     | A part that opens and closes                                          |
| `Breadcrumbs`     | Future  | `items`, `label`                                                                                                                                        | The position in a hierarchy                                           |
| `Pagination`      | Future  | `page`, `total`, `onPick`, `label`, `disabled`                                                                                                          | The pages of a long list                                              |
| `Stat`            | Future  | `label`, `value`, `trend`, `detail`                                                                                                                     | An important number                                                   |

### 5.4 Rows and menu parts

| Component         | Status  | Main props                                                                                                                                                                                                                                                                                                       | Use                                                                            |
| ----------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `ListItem`        | New     | `leading`, `title`, `tooltip`, `marks`, `detail`, `inline`, `trailing`, `actions`, `showActions`. `href`, `onclick`, or `for` (the `id` of its checkbox). `variant`: `plain`, `card`. `size`: `xs`, `sm`, `md`, `lg`. `selected`, `faded`, `color`, `struck`, `truncate`, `handle`, `dragged`                    | Each row of a list. `actions` appear at the hover and the focus                |
| `NavItem`         | New     | `label`, `icon` or `color` (a dot) or `leading`, `href` or `onclick`, `current`, `selected`, `hint`, `count`, `indicator`, `tone`: `neutral`, `danger`. `nested`, `items` (its sub-pages), `action`, `field` (replaces the label during a change), `collapsed` (by default, as the `Sidebar`), `as`: `li`, `div` | A link or an action of the side panel. If collapsed, a tooltip gives its label |
| `DropdownItem`    | Current | `icon` or `leading`, `detail`, `checked`, `selected`, `disabled`, `tone`, `keepOpen`                                                                                                                                                                                                                             | An action of a menu                                                            |
| `DropdownSection` | Current | `label`                                                                                                                                                                                                                                                                                                          | A group of actions                                                             |
| `DropdownDivider` | Current | None                                                                                                                                                                                                                                                                                                             | A line between two groups                                                      |
| `DropdownButton`  | Current | The props of `Button`                                                                                                                                                                                                                                                                                            | A button that opens a menu                                                     |
| `DropdownTrigger` | Current | None                                                                                                                                                                                                                                                                                                             | Another element that opens a menu                                              |
| `DropdownSelect`  | Current | `size`: `sm`, `md`. `leading`, `none`, `disabled`, `collapsed` (by default, as the `Sidebar`)                                                                                                                                                                                                                    | A button that shows the value of a menu and looks like a select                |

## 6. Organisms

### 6.1 Floating elements

| Component           | Status  | Main props                                                                                                                    | Use                                                           |
| ------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `Dropdown`          | Current | `open`                                                                                                                        | The state of a menu                                           |
| `DropdownMenu`      | Current | `placement`, `label`, `compact`, `keepOpenOnClick`                                                                            | The surface of a menu                                         |
| `DropdownSubmenu`   | Current | `label`, `icon`, `compact`                                                                                                    | A menu in a menu                                              |
| `Popover`           | New     | `open`, `trigger` or `anchor`, `placement`, `size`, `label`, `header`, `footer`, `padding`, `manual`                          | A panel that a click opens                                    |
| `HoverCard`         | New     | `open`, `trigger`, `label`, `header`, `footer`, `size`                                                                        | A panel that a hover opens, for example the preview of a note |
| `Modal`             | Changed | `show`, `title`, `size`: `sm`, `md`, `lg`, `xl`. `header` (at the side of the title), `actions`, `onSubmit`, `onCloseRequest` | A task that stops the rest of the screen                      |
| `ConfirmDialog`     | New     | `show`, `title`, `tone`: `neutral`, `danger`. `confirmLabel`, `cancelLabel`, `onConfirm`, `disabled`, `pending`               | A question before an important action                         |
| `UnsavedLeaveModal` | Changed | The current props. It uses `ConfirmDialog`                                                                                    | A question before the loss of a change                        |
| `ActionBar`         | New     | `label`, `count`, `detail`, `stacked`, `actions`, `onClear`                                                                   | The actions on the selected elements, above the end of a list |
| `Drawer`            | New     | The props of `Modal`, and `side`: `left`, `right`                                                                             | Details at the side, without the loss of the screen           |
| `CommandPalette`    | New     | `show`, `query`, `label`, `groups`, `onPick`, `searching`, `pending`, `error`, `alternateLabel`                               | All actions and objects from the keyboard                     |

### 6.2 Messages

| Component      | Status  | Main props                                                                                                               | Use                                             |
| -------------- | ------- | ------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------- |
| `Banner`       | New     | `tone`, `icon`, `title`, `detail`, `stacked`, `size`: `sm`, `md`. `actions`, `onDismiss`, `collapsible`, `open`, `error` | A message at the top of a screen                |
| `ErrorBanner`  | Changed | The current props. It uses `Banner` with the tone `danger`                                                               | An action that failed                           |
| `Toaster`      | Current | `toasts`: those of the application by default                                                                            | The temporary messages                          |
| `Toast`        | New     | `message`, `tone`, `action`, `onDismiss`                                                                                 | One temporary message. `Toaster` contains it    |
| `EmptyState`   | New     | `icon` or `illustration`, `title`, `hint`, `actions`, `size`: `sm`, `lg`. `tone` or `color`, `level`                     | A list or a screen without content              |
| `LoadingState` | Changed | `label`, `size`: `sm`, `lg`                                                                                              | A screen that loads. An error uses `ErrorState` |
| `ErrorState`   | New     | `title`, `detail`, `onRetry`, `retryLabel`, `pending`                                                                    | A screen that cannot load                       |

### 6.3 Collections

| Component      | Status  | Main props                                                                                                                                                           | Use                               |
| -------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| `List`         | New     | `items`, `item`, `itemKey`, or `children`. `divided`, `framed`, `gap`, `ordered`, `empty`, `label`                                                                   | A vertical list of `ListItem`     |
| `SortableList` | New     | The props of `List`, `itemTitle`, `onReorder`, `handle`, `orientation`, `moves`, `disabled`                                                                          | A list that the user can reorder  |
| `Table`        | Changed | `columns`, `rows`, `groups`, `rowKey`, `label`, `empty`, `footer`, `framed`, `stickyHeader`, `stickyColumn`, `sort`, `surface`: `page`, `raised`. `size`: `sm`, `md` | Data with columns                 |
| `KanbanBoard`  | New     | `columns` (`fill` or `fixed`), `label`, `padding`                                                                                                                    | A board with columns              |
| `KanbanColumn` | New     | `title`, `leading`, `tone`, `marks`, `count`, `detail`, `subtitle`, `header`, `hint`, `empty`, `stickyHeader`, `accepts`, `onDrop`                                   | One column of a board             |
| `KanbanCard`   | New     | `title`, `leading`, `actions`, `meta`, `footer`, `progress`, `onOpen`, `completed`, `muted`, `faded`, `selected`, `color`, `dragged`                                 | One card of a board               |
| `TreeList`     | Future  | `items`, `label`, `expanded`, `selected`, `onSelect`, `leading`, `trailing`                                                                                          | A hierarchy, for example subtasks |

### 6.4 Time

These components receive numbers and labels. They do not know `Day`, `Month`, or `Week` of `core/time`.

| Component        | Status | Main props                                                                                                                          | Use                                 |
| ---------------- | ------ | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------- |
| `Calendar`       | New    | `weeks`, `weekdays`, `title`, `focused`, `onMove`, `onSelect`, `onPrevious`, `onNext`, `selected`, `range`, `min`, `max`, `marksOf` | One month in a grid                 |
| `CalendarCell`   | New    | `number`, `label`, `today`, `selected`, `outside`, `inRange`, `marks`                                                               | One day of a grid                   |
| `DayColumn`      | New    | `label`, `fullLabel`, `detail`, `today`, `selected`, `actions`, `extraActions`, `empty`                                             | One day of a week, with its content |
| `Timeline`       | Future | `label`, `columns`, `rows`, `row`, `scale`, `today`                                                                                 | The grid of a Gantt mode            |
| `TimelineBar`    | Future | `start`, `end`, `label`, `detail`, `tone` or `color`, `progress`                                                                    | One task on a timeline              |
| `TimelineMarker` | Future | `at`, `label`, `tone`, `line`                                                                                                       | A milestone, or the current day     |

A future specification of the Gantt mode can change the API of the three `Timeline` components.

### 6.5 Fields and buttons with a floating element

These components are organisms, because they contain a `Popover` or a menu.
`ComboboxList` has no other use: it is the list of `FieldCombobox` and `FieldTokens`.

| Component        | Status | Main props                                                            | Use                                              |
| ---------------- | ------ | --------------------------------------------------------------------- | ------------------------------------------------ |
| `FieldDate`      | New    | `calendar`, `value`, `onChange`, `min`, `max`, `clearable`, `marksOf` | A date, with a `Calendar` in a `Popover`         |
| `FieldDateRange` | Future | `calendar`, `value`, `onChange`, `min`, `max`, `clearable`, `presets` | A start and an end, for example for a Gantt mode |
| `FieldCombobox`  | New    | `options`, `onSearch`, `searching`, `creatable`                       | One choice in a long list, with a search         |
| `FieldTokens`    | New    | `options`, `values`, `onSearch`, `searching`, `creatable`, `max`      | Some values shown as chips, for example tags     |
| `SplitButton`    | New    | The props of `Button`, and `menu`, `menuLabel`, `placement`           | A main action with alternatives                  |

### 6.6 Navigation, form, and text

| Component        | Status | Main props                                                                                                                        | Use                                                                         |
| ---------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| `Sidebar`        | New    | `collapsed`, `header`, `children`, `scrollable`, `footer`, `label`                                                                | The side panel. If collapsed, it only shows the icons                       |
| `SidebarSection` | New    | `title`, `label`, `action`, `collapsible`, `open`, `divided`, `list`, `loading`, `expandedOnly`, `as`: `section`, `nav`, `footer` | A group of `NavItem`. The collapsed side panel does not show `expandedOnly` |
| `SidebarToggle`  | New    | `onToggle`, `shortcut`, `labels`, `collapsed` (by default, as the `Sidebar`)                                                      | Opens and closes the side panel. The application keeps the state            |
| `Tabs`           | New    | `tabs`, `value`, `label`, `panel`, `keepPanels`, `size`: `sm`, `md`                                                               | Some contents in the same place                                             |
| `Form`           | New    | `onSubmit`, `pending`, `error`, `actions`, `stacked`, `gap`                                                                       | The fields, the error, and the actions of a form                            |
| `FilterBar`      | New    | `label`, `search`, `filters`, `applied`, `onClear`, `end`                                                                         | The search and the filters above a list                                     |
| `Prose`          | New    | `size`: `sm`, `md`. `muted`                                                                                                       | The style of the HTML that comes from Markdown                              |
| `Wizard`         | Future | `steps`, `current`, `label`, `canContinue`, `onContinue`, `onFinish`, `pending`, `error`                                          | A form with some steps                                                      |

### 6.7 Charts

These components receive values, colors, and labels. They use the package `d3-shape`, which the project already contains.

| Component       | Status  | Main props                                                                                         | Use                                                                                                        |
| --------------- | ------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `DonutChart`    | Current | `items`, `active`, `spot`, `emptyColor`, `center`                                                  | Values that share a total, for example the progress of a chantier                                          |
| `DonutSlice`    | Current | `slice`, `fill`, `isActive`, `isFaded`                                                             | One slice. The fill `dotted` is for what the total leaves out. `DonutChart` contains it                    |
| `DonutSpot`     | Current | `slice`, `color`                                                                                   | The light on a part of a slice. `DonutChart` contains it                                                   |
| `Constellation` | New     | `people`, `groups`, `lines`, `active`, `pinned`, `corner`, `caption`                               | People around what they work on. It fills its container. The `ghosts` of a line are the lights that go out |
| `ChartLegend`   | Current | `label`, `items`, `active`                                                                         | The same values in words. The focus on an item highlights it in the chart                                  |
| `LineChart`     | New     | `label`, `from`, `to`, `points`, `lines`, `ticks`, `reference`, `bands`, `mark`, `range`, `format` | Values that change over time, for example the progress of a sprint                                         |
| `DotPlot`       | New     | `label`, `rows`, `max`, `unit`, `shadedFrom`, `onOpen`                                             | Elements on an axis of numbers, by row. Each dot opens its element                                         |
| `BarList`       | New     | `label`, `items`                                                                                   | Values to compare, with a name and a bar for each                                                          |
| `ChartTable`    | New     | `label`, `columns`, `rows`, `textColumns`                                                          | The numbers of a chart as a table, in the place of the chart                                               |
| `ChartTip`      | New     | `details`, `x`, `y`, `width`                                                                       | The details of a value. `LineChart` and `DotPlot` contain it                                               |

`Constellation` contains its own words: each person and each group is a button with a name. A group with an `href` is a link.
`DonutChart` is only a drawing. A `ChartLegend` always gives the same facts to a screen reader.
`LineChart`, `DotPlot`, and `BarList` contain their own words. A button on the screen always replaces them with a `ChartTable`.
The preview of `DonutChart` also shows `DonutSlice` and `DonutSpot`.

## 7. Wrappers

### 7.1 Page

| Component       | Status  | Main props                                                                                                       | Use                                                                     |
| --------------- | ------- | ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| `AppShell`      | New     | `sidebar`, `banner`                                                                                              | The frame of the application. It contains the `main` element            |
| `Page`          | New     | `width`: `sm`, `md`, `lg`, `full`. `padding`, `gap`, `scroll`, `fill`, `label`                                   | The content of a route                                                  |
| `PageHeader`    | New     | `title`, `subtitle`, `back`, `meta`, `actions`, `details`, `aside`, `divided`                                    | The top of a page. After a change of page, its title receives the focus |
| `Section`       | New     | `title`, `hint`, `actions`, `level`, `size`: `caption`, `control`, `title`. `leading`, `count`, `gap`, `divided` | A part of a page                                                        |
| `Toolbar`       | New     | `label`, `start`, `end`, `gap`, `raised`                                                                         | A row of actions                                                        |
| `SettingsPage`  | Changed | `title`, `intro`, `toolbar`, and the props of `Page`                                                             | A page of the settings. Current name: `SettingsContainer`               |
| `SettingsGroup` | New     | `title`, `hint`, `leading`, `actions`, `footer`, `level`, `gap`, `tone`                                          | A group of settings in a card                                           |

### 7.2 Content

| Component    | Status | Main props                                                                                                                                           | Use                                                                                                                                                |
| ------------ | ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Card`       | New    | `padding`, `gap`, `tone`, `color`, `header`, `stickyHeader`, `footer`, `interactive`, `selected`, `variant`: `solid`, `dashed`. `faded`, `as`        | A group of related content. If `interactive`, the control with `data-card-action` covers the card. Give the class `relative` to the other controls |
| `Stack`      | New    | `gap`, `align`, `as`                                                                                                                                 | Elements in a column                                                                                                                               |
| `Inline`     | New    | `gap`, `align`, `justify`, `wrap`, `as`                                                                                                              | Elements in a row                                                                                                                                  |
| `Grid`       | Future | `columns`, `minColumn`: `sm`, `md`, `lg`. `gap`, `as`                                                                                                | Elements in a grid                                                                                                                                 |
| `Center`     | Future | `axis`, `fill`, `gap`                                                                                                                                | An element in the center                                                                                                                           |
| `ScrollArea` | New    | `axis`, `fade`, `label`, `padding`, `contained`                                                                                                      | A content that scrolls                                                                                                                             |
| `SplitPane`  | New    | `start`, `end`, `ratio`, `aside`, `gap`, `divided`, `collapseBelow`: `sm`, `md`, `lg`. `collapsed`, `shown`, `resizable`, `resizeLabel`, `onResized` | Two contents side by side. If there is no space, one is under the other, or only `shown` is visible                                                |
| `Reveal`     | Future | `show`, `effect`: `fade`, `slide`, `scale`                                                                                                           | The entry and the exit of an element                                                                                                               |
| `Draggable`  | New    | `item`, `group`, `handle`, `onHandleClick`, `layout`, `disabled`                                                                                     | An element that the user can move                                                                                                                  |
| `DropZone`   | New    | `accepts`, `onDrop`, `label`, `orientation`, `gap`, `disabled`                                                                                       | A place that receives an element                                                                                                                   |
| `Sticky`     | Future | `edge`, `offset`, `surface`: `page`, `panel`, `raised`, `none`                                                                                       | An element that stays visible during the scroll                                                                                                    |

`Stack`, `Inline`, and `Grid` are the usual method. Use the placement classes for the other cases.

## 8. Migration of the current files

These tables contain each component outside `shared/ui/`. They show that the catalog is sufficient for the current screens.
The domain components stay. They contain the data and the behavior, and they contain only shared components and placement.

### 8.1 `core`

| Current file          | Shared components                                                         |
| --------------------- | ------------------------------------------------------------------------- |
| `MarkdownCheatsheet`  | `Popover`, `IconButton`, `DescriptionList`, `Kbd`, `Code`, `ShortcutHint` |
| `MarkdownContent`     | `Prose`, `Checkbox`, `Link`, `Chip`                                       |
| `MarkdownEditor`      | `FieldTextArea`                                                           |
| `MarkdownPreview`     | `Surface`, `ScrollArea`, `Heading`, `EmptyState`                          |
| `MarkdownSplitEditor` | `SplitPane`, `Tabs`                                                       |
| `DatePickerModal`     | `Modal`, `Calendar`                                                       |
| `NotionColorDot`      | `Dot`                                                                     |

### 8.2 `domains/agenda`, `domains/notes`, and `domains/tags`

| Current file           | Shared components                                                                                         |
| ---------------------- | --------------------------------------------------------------------------------------------------------- |
| `CalendarMonth`        | `Stack`, `LoadingState`, `InlineMessage`, `Text`                                                          |
| `CalendarWeek`         | `Collapse`, `DayColumn`, `Dot`, `Count`, `List`, `Pressable`, `VisuallyHidden`, `Highlight`, `IconButton` |
| `UnplannedMatches`     | `List`, `LoadingState`, `InlineMessage`                                                                   |
| `VerticalCalendar`     | `SearchField`, `Collapse`, `Stack`, `EmptyState`, `LoadingState`, `InlineMessage`                         |
| `NoteMarker`           | `HoverCard`, `IconButton`, `Text`, `Link`                                                                 |
| `NotePanel`            | `Page`, `PageHeader`, `Divider`, `SaveStatus`, `ErrorBanner`, `UnsavedLeaveModal`                         |
| `NoteSharing`          | `Button`, `ConfirmDialog`, `Inline`, `Text`, `Icon`                                                       |
| `TeamNote`             | `Inline`, `Text`                                                                                          |
| `TeamNotes`            | `ScrollArea`, `Collapse`, `Grid`, `Card`, `InlineMessage`                                                 |
| `TeamNotesMarker`      | `HoverCard`, `Button`, `Icon`, `Link`, `Divider`                                                          |
| `SidePanelTag`         | `NavItem`, `EditableText`, `IconButton`, `DropdownTrigger`                                                |
| `SidePanelTagDropdown` | `Dropdown`, `DropdownMenu`, `DropdownItem`, `DropdownDivider`, `Dot`                                      |
| `TagForm`              | `Form`, `FieldText`, `FieldColor`, `Button`, `ConfirmButton`                                              |
| `TagUpsertModal`       | `Modal`                                                                                                   |
| `TagsEmptyState`       | `Card`, `Pressable`, `EmptyState`, `IconTile`                                                             |

### 8.3 `domains/integrations` and `domains/workspaces`

| Current file              | Shared components                                                              |
| ------------------------- | ------------------------------------------------------------------------------ |
| `GitHubCard`              | `DescriptionList`, `Code`, `Text`, `InlineMessage`, `ButtonGroup`, `Button`    |
| `GitHubConnectModal`      | `Modal`, `Form`, `Card`, `Steps`, `FieldRadio`, `Badge`, `Code`, `Link`        |
| `IntegrationCard`         | `SettingsGroup`, `IconTile`, `Badge`, `Button`                                 |
| `IntegrationsSettings`    | `SettingsPage`, `Toolbar`, `Text`                                              |
| `LinksBehaviorSettings`   | `SettingsGroup`, `FieldCheckbox`, `ErrorBanner`                                |
| `NotionCard`              | `DescriptionList`, `Text`, `InlineMessage`, `ButtonGroup`, `Button`            |
| `NotionConnectModal`      | `Modal`, `Form`, `Card`, `Steps`, `FieldSecret`, `InlineMessage`, `Link`       |
| `AutoBackupSettings`      | `Card`, `Inline`, `FieldCheckbox`, `FieldText`, `ErrorBanner`                  |
| `BackupKindBadge`         | `Badge`                                                                        |
| `BackupRestoreAsNewModal` | `Modal`, `Text`, `ErrorBanner`                                                 |
| `BackupRestoreModal`      | `ConfirmDialog`, `Code`, `InlineMessage`, `ErrorBanner`                        |
| `BackupsSettings`         | `SettingsPage`, `Toolbar`, `Button`, `LoadingState`, `ErrorBanner`             |
| `BackupsTable`            | `Table`, `IconButton`, `ConfirmButton`, `EmptyState`, `Text`                   |
| `SidePanelWorkspace`      | `NavItem`, `Avatar`                                                            |
| `WorkspaceAvatar`         | `Avatar`                                                                       |
| `WorkspaceForm`           | `Form`, `FieldText`, `FieldFile`, `Button`                                     |
| `WorkspacePicker`         | `Dropdown`, `DropdownSelect`, `DropdownMenu`, `DropdownItem`, `Avatar`, `Text` |
| `WorkspaceRemoveModal`    | `Modal`, `Card`, `FieldCheckbox`, `FieldText`, `Code`, `Button`                |
| `WorkspaceSettings`       | `SettingsPage`, `Stack`, `Pressable`, `IconTile`, `Text`, `ErrorBanner`        |
| `WorkspaceUpsertModal`    | `Modal`, `ErrorBanner`                                                         |
| `WorkspacesTable`         | `Table`, `Code`, `Text`, `IconButton`                                          |
| `PreviousVersionBadge`    | `Badge`                                                                        |
| `WorkspacePathField`      | `FieldFile`                                                                    |

### 8.4 `domains/tickets`

| Current file                     | Shared components                                                                                                                                            |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `board/BoardCard`                | `Draggable`, `DropZone`, `Icon`, `IconButton`, `Inline`, `KanbanCard`, `TagLabel`, `Text`                                                                    |
| `board/BoardColumn`              | `KanbanColumn`, `List`                                                                                                                                       |
| `board/TicketBoard`              | `ErrorState`, `FilterBar`, `KanbanBoard`, `LoadingState`, `Page`, `SearchField`, `VisuallyHidden`                                                            |
| `links/AddLinkModal`             | `ErrorBanner`, `Modal`, `FieldCheckbox`, `FieldText`, `Button`, `Icon`, `Link`, `Text`, `Card`, `Inline`, `Stack`                                            |
| `links/ConnectIntegrationTip`    | `Banner`, `Button`                                                                                                                                           |
| `links/GitHubIssueDetails`       | `DescriptionList`                                                                                                                                            |
| `links/GitHubLinkPopover`        | `Popover`, `TagLabel`, `Text`                                                                                                                                |
| `links/GitHubPullDetails`        | `List`, `DescriptionList`, `Icon`, `ProgressRing`, `Text`, `VisuallyHidden`, `Inline`, `ScrollArea`, `Stack`                                                 |
| `links/GitHubRelatedItems`       | `List`, `Text`, `Inline`                                                                                                                                     |
| `links/LinkChip`                 | `Popover`, `Chip`, `Divider`, `Skeleton`, `VisuallyHidden`                                                                                                   |
| `links/LinkKindIcon`             | `Icon`                                                                                                                                                       |
| `links/LinkPopover`              | `ErrorBanner`, `Popover`, `InlineMessage`, `Button`, `Divider`, `Heading`, `IconButton`, `Text`, `Inline`, `Stack`                                           |
| `links/LinkStatusWord`           | `Badge`                                                                                                                                                      |
| `links/LinkStatusesIndicator`    | `Chip`, `Inline`                                                                                                                                             |
| `links/LinksMarker`              | `HoverCard`, `List`, `Button`, `Icon`, `Text`                                                                                                                |
| `links/NotionDoneRuleModal`      | `ErrorBanner`, `LoadingState`, `Modal`, `FieldCheckbox`, `FieldRadio`, `FieldSet`, `Badge`, `Button`, `Text`, `Inline`                                       |
| `links/NotionDoneRules`          | `ErrorBanner`, `List`, `Button`, `Text`, `Inline`, `Section`                                                                                                 |
| `links/NotionLinkPopover`        | `Popover`, `CopyButton`, `DescriptionList`, `Button`, `Text`, `Inline`                                                                                       |
| `links/TicketLinkChip`           | `Popover`                                                                                                                                                    |
| `links/TicketLinksEditor`        | `Form`, `List`, `FieldText`, `InlineMessage`, `ListItem`, `Button`, `Heading`, `IconButton`, `Text`, `Card`, `Inline`, `ScrollArea`, `Stack`                 |
| `bulkEdit/BulkEditBar`           | `ActionBar`, `Button`, `Text`, `Stack`                                                                                                                       |
| `bulkEdit/BulkEditReview`        | `List`, `Modal`, `Collapse`, `Button`, `Icon`, `ProgressBar`, `Spinner`, `Text`, `VisuallyHidden`, `Card`, `Inline`, `ScrollArea`, `Stack`                   |
| `bulkEdit/BulkEditSettingsModal` | `ErrorBanner`, `List`, `LoadingState`, `Modal`, `FieldSelect`, `FieldSet`, `InlineMessage`, `ListItem`, `Button`, `Checkbox`, `Text`, `Inline`, `ScrollArea` |
| `bulkEdit/BulkEditTool`          | None. It contains only other domain components                                                                                                               |
| `bulkEdit/ChoiceRow`             | `Dropdown`, `DropdownMenu`, `Chip`, `DropdownItem`, `DropdownSelect`, `Text`, `Inline`                                                                       |
| `bulkEdit/OptionPill`            | `Text`, `Inline`                                                                                                                                             |
| `bulkEdit/ReviewRow`             | `ListItem`, `Text`, `Inline`                                                                                                                                 |
| `bulkEdit/SelectAllTickets`      | `FieldCheckbox`, `Text`                                                                                                                                      |
| `bulkEdit/SprintNames`           | `Icon`, `Text`, `Inline`                                                                                                                                     |
| `bulkEdit/TicketPick`            | `Checkbox`                                                                                                                                                   |
| `sync/LinkedTicketsPicker`       | `List`, `ListItem`, `Button`, `Checkbox`, `Text`, `Card`, `ScrollArea`, `Section`                                                                            |
| `sync/NextSprintSync`            | `Banner`, `Button`                                                                                                                                           |
| `sync/NotionPeople`              | `Text`, `VisuallyHidden`, `Inline`                                                                                                                           |
| `sync/OpenInNotionButton`        | `IconButton`                                                                                                                                                 |
| `sync/SprintSyncStart`           | `ErrorBanner`, `LoadingState`, `ButtonGroup`, `FieldSelect`, `Button`, `Text`, `Stack`                                                                       |
| `sync/SprintTeamsPicker`         | `List`, `FieldCheckbox`, `FieldSelect`, `ListItem`, `Badge`, `Button`, `Checkbox`, `Text`, `Card`, `Inline`, `ScrollArea`, `Stack`                           |
| `sync/SyncedTicketsSettings`     | `Button`, `Text`, `Inline`, `Section`, `Stack`                                                                                                               |
| `sync/TicketColumnsForm`         | `Form`, `DescriptionList`, `FieldCheckbox`, `FieldSelect`, `FieldSet`, `InlineMessage`, `Text`, `Card`, `Inline`                                             |
| `sync/TicketSetup`               | `ErrorBanner`, `ButtonGroup`, `InlineMessage`, `Button`, `Text`, `ScrollArea`, `Stack`                                                                       |
| `sync/TicketSetupForm`           | `ErrorBanner`, `LoadingState`, `FieldSelect`, `InlineMessage`                                                                                                |
| `sync/TicketSetupModal`          | `Modal`                                                                                                                                                      |
| `sync/TicketStatusesModal`       | `ErrorBanner`, `Modal`, `SortableList`, `FieldCheckbox`, `ListItem`, `Button`, `Checkbox`, `Text`, `Inline`, `ScrollArea`, `Select`                          |
| `sync/TicketSyncStart`           | `ErrorBanner`, `List`, `LoadingState`, `ButtonGroup`, `Collapse`, `Button`, `Text`, `Card`, `Inline`, `ScrollArea`, `Stack`                                  |
| `sync/TicketSyncStartModal`      | `ErrorBanner`, `Modal`                                                                                                                                       |
| `sync/TicketSyncStopModal`       | `ConfirmDialog`, `ErrorBanner`, `Text`, `Stack`                                                                                                              |
| `sync/TicketSyncSwitch`          | `List`, `FieldSwitch`, `ListItem`, `StatusLine`, `Button`, `Divider`, `Link`, `Text`, `Card`, `Inline`                                                       |
| `HiddenTicketsNote`              | `Button`, `Inline`, `Text`                                                                                                                                   |
| `MatchingTicketsOffer`           | None. It contains only other domain components                                                                                                               |
| `ShowMoreTickets`                | `Button`                                                                                                                                                     |
| `SprintEndOffer`                 | `Banner`, `Button`                                                                                                                                           |
| `SprintOffers`                   | None. It contains only other domain components                                                                                                               |
| `SprintTicketsOffer`             | None. It contains only other domain components                                                                                                               |
| `TicketAssignee`                 | None. It contains only other domain components                                                                                                               |
| `TicketAssigneeField`            | `Dropdown`, `DropdownMenu`, `DropdownSelect`, `Field`                                                                                                        |
| `TicketAssigneeFilterMenu`       | `Chip`, `Dropdown`, `DropdownDivider`, `DropdownItem`, `DropdownMenu`, `DropdownTrigger`, `IconButton`                                                       |
| `TicketAssigneeItems`            | `DropdownDivider`, `DropdownItem`                                                                                                                            |
| `TicketBadge`                    | `Badge`                                                                                                                                                      |
| `TicketCheckbox`                 | `Checkbox`                                                                                                                                                   |
| `TicketCreateSection`            | `FieldText`, `Icon`, `InlineMessage`, `Kbd`, `ListItem`, `Popover`, `Stack`, `Text`, `VisuallyHidden`                                                        |
| `TicketDescriptionField`         | `ErrorBanner`, `Inline`, `SaveStatus`, `Text`, `UnsavedLeaveModal`                                                                                           |
| `TicketDescriptionMarker`        | `Button`, `HoverCard`, `IconButton`, `Inline`, `Text`                                                                                                        |
| `TicketDropdownMenu`             | `Dot`, `Dropdown`, `DropdownDivider`, `DropdownItem`, `DropdownMenu`, `DropdownSubmenu`                                                                      |
| `TicketForm`                     | `Button`, `FieldCheckbox`, `FieldDate`, `FieldText`, `Inline`, `SplitPane`, `Stack`, `Text`                                                                  |
| `TicketLineItem`                 | `Button`, `Divider`, `EditableText`, `Icon`, `IconButton`, `Inline`, `ListItem`, `TagLabel`, `Text`                                                          |
| `TicketList`                     | `Divider`, `ScrollArea`, `SortableList`, `Stack`                                                                                                             |
| `TicketPanel`                    | `ErrorState`, `FilterBar`, `LoadingState`, `Page`, `SearchField`                                                                                             |
| `TicketPanelFilters`             | `Chip`                                                                                                                                                       |
| `TicketPlanningField`            | `Dot`, `Dropdown`, `DropdownMenu`, `DropdownSelect`, `Field`                                                                                                 |
| `TicketPlanningItems`            | `Dot`, `DropdownDivider`, `DropdownItem`, `DropdownSection`                                                                                                  |
| `TicketPlanningMarks`            | `Icon`, `Inline`, `TagLabel`, `Text`                                                                                                                         |
| `TicketSortMenu`                 | `Dropdown`, `DropdownDivider`, `DropdownItem`, `DropdownMenu`, `DropdownSelect`                                                                              |
| `TicketSummaryItem`              | `Highlight`, `IconButton`, `Inline`, `ListItem`, `TagLabel`                                                                                                  |
| `TicketTagsEditor`               | `Chip`, `Dot`, `Dropdown`, `DropdownItem`, `DropdownMenu`, `DropdownTrigger`, `IconButton`, `Inline`, `Section`, `Text`                                      |
| `TicketTasks`                    | `Badge`, `VisuallyHidden`                                                                                                                                    |
| `TicketUpsertModal`              | `Modal`                                                                                                                                                      |
| `TicketWindow`                   | None. It contains only other domain components                                                                                                               |
| `TicketsEmptyState`              | `Button`, `Dot`, `EmptyState`                                                                                                                                |
| `TicketsOffer`                   | `Banner`, `Button`, `Checkbox`, `List`, `ListItem`, `ScrollArea`, `Stack`, `Text`                                                                            |
| `UnfinishedTicketsBanner`        | `Banner`, `Button`, `Inline`, `List`, `ListItem`, `ScrollArea`, `Section`, `Stack`, `TagLabel`                                                               |

### 8.5 `domains/planning`

| Current file           | Shared components                                                                                                                                                                                                       |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `AddedChantierActions` | `Button`, `Inline`                                                                                                                                                                                                      |
| `AddedChantierPick`    | `Checkbox`, `Dot`                                                                                                                                                                                                       |
| `AddedChantiersBar`    | `Toolbar`, `FieldCheckbox`, `Button`, `Inline`                                                                                                                                                                          |
| `AddedLeadSelect`      | `Dropdown`, `DropdownMenu`, `DropdownSelect`, `DropdownItem`                                                                                                                                                            |
| `ChantierHeader`       | `Button`, `Text`, `ErrorBanner`, `PageHeader`, `ScrollArea`                                                                                                                                                             |
| `ChantierItem`         | `AvatarStack`, `Dot`, `Inline`, `ListItem`, `Text`                                                                                                                                                                      |
| `ChantierNotices`      | `Banner`, `Button`, `ConfirmButton`, `ErrorBanner`                                                                                                                                                                      |
| `ChantierNotionLink`   | `Section`, `Form`, `FieldText`, `Button`, `ConfirmButton`, `ErrorBanner`, `Inline`, `Text`                                                                                                                              |
| `ChantierOverview`     | `Button`                                                                                                                                                                                                                |
| `ChantierUpsertModal`  | `Modal`, `Form`, `FieldText`, `FieldTextArea`, `FieldColor`, `Button`, `ConfirmButton`, `ErrorBanner`, `Text`                                                                                                           |
| `ChantiersNotionLine`  | None. It contains only other domain components                                                                                                                                                                          |
| `DismissedChantiers`   | `Collapse`, `List`, `ListItem`, `Button`, `Dot`                                                                                                                                                                         |
| `ItemProgress`         | None. It contains only other domain components                                                                                                                                                                          |
| `NotionColumnsForm`    | `Form`, `FieldSelect`, `FieldSet`, `FieldCheckbox`, `Dot`, `InlineMessage`, `Text`                                                                                                                                      |
| `NotionDatabasePicker` | `SearchField`, `List`, `ListItem`, `Text`, `ErrorBanner`, `LoadingState`, `ScrollArea`, `Surface`                                                                                                                       |
| `NotionImportModal`    | `Modal`, `ErrorBanner`                                                                                                                                                                                                  |
| `NotionPages`          | `LoadingState`, `InlineMessage`, `Button`, `ErrorState`, `ListItem`                                                                                                                                                     |
| `NotionPagesPicker`    | `SearchField`, `FieldSelect`, `FieldCheckbox`, `Chip`, `List`, `ListItem`, `Checkbox`, `Dot`, `ScrollArea`, `ButtonGroup`, `ErrorBanner`, `Button`, `EmptyState`, `Inline`, `InlineMessage`, `Stack`, `Surface`, `Text` |
| `NotionSetup`          | `Button`, `ConfirmButton`, `ButtonGroup`, `InlineMessage`, `ErrorBanner`, `Text`, `ListItem`, `LoadingState`, `ScrollArea`                                                                                              |
| `NotionStatusLine`     | `StatusLine`, `Button`, `InlineMessage`, `Surface`, `Text`                                                                                                                                                              |
| `NotionSuggestions`    | `Banner`, `Button`                                                                                                                                                                                                      |
| `PageValues`           | `DescriptionList`, `Dot`, `VisuallyHidden`                                                                                                                                                                              |
| `PlanningOverview`     | `Page`, `PageHeader`, `Section`, `Collapse`, `List`, `Dot`, `EmptyState`, `Button`                                                                                                                                      |
| `PlanningProgress`     | `ProgressBar`, `StatusLine`, `ProgressBarPart`, `Stack`, `Text`                                                                                                                                                         |
| `ProgressDonut`        | `DonutChart`                                                                                                                                                                                                            |
| `ProgressLegend`       | `ChartLegend`, `Text`                                                                                                                                                                                                   |
| `SprintBadge`          | `Badge`                                                                                                                                                                                                                 |
| `SprintHeader`         | `Button`, `Text`, `PageHeader`, `ScrollArea`                                                                                                                                                                            |
| `SprintNotices`        | `Banner`, `Button`, `ConfirmButton`, `ErrorBanner`                                                                                                                                                                      |
| `SprintOverview`       | `Button`, `Text`, `Inline`, `ListItem`                                                                                                                                                                                  |
| `SprintUpsertModal`    | `Modal`, `FieldText`, `FieldTextArea`, `FieldDate`, `Button`, `ConfirmButton`, `InlineMessage`, `ErrorBanner`, `Card`, `Text`                                                                                           |
| `SprintsNotionLine`    | None. It contains only other domain components                                                                                                                                                                          |
| `SprintsNotionModal`   | `Modal`, `Form`, `FieldSelect`, `List`, `ListItem`, `LoadingState`, `InlineMessage`, `ConfirmButton`, `ErrorBanner`, `Button`, `Section`, `Text`                                                                        |
| `UnavailablePage`      | `Text`                                                                                                                                                                                                                  |
| `UnweightedNote`       | `Text`                                                                                                                                                                                                                  |

### 8.6 `domains/people`, `domains/recap`, and `domains/team`

| Current file         | Shared components                                                                                                                                                                                                |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `CardTickets`        | `Divider`, `List`, `ListItem`, `Dot`                                                                                                                                                                             |
| `ChantierCard`       | `Card`, `Heading`, `Pressable`, `ProgressBar`, `Inline`, `Dot`, `Text`                                                                                                                                           |
| `ChantierCards`      | `Section`, `List`, `Card`, `Collapse`, `Stack`, `Pressable`, `Dot`, `Text`                                                                                                                                       |
| `ConstellationPanel` | `ErrorState`, `LoadingState`                                                                                                                                                                                     |
| `GitHubAccount`      | `Dropdown`, `DropdownButton`, `DropdownMenu`, `DropdownSection`, `DropdownItem`, `DropdownDivider`, `SplitButton`, `Inline`, `Icon`, `Text`                                                                      |
| `OpenPageButton`     | `IconButton`                                                                                                                                                                                                     |
| `PeopleList`         | `SortableList`, `ListItem`, `Badge`, `IconButton`, `animateMoves`                                                                                                                                                |
| `PeopleRow`          | `Button`, `PersonToggle`, `Inline`, `ScrollArea`                                                                                                                                                                 |
| `PeopleSettings`     | `SettingsGroup`, `Section`, `Text`, `Button`, `InlineMessage`, `LoadingState`, `ErrorBanner`                                                                                                                     |
| `PeopleToAdd`        | `Section`, `SearchField`, `Inline`, `Chip`, `Icon`, `Text`, `animateMoves`                                                                                                                                       |
| `PersonAvatar`       | `Avatar`                                                                                                                                                                                                         |
| `PressedPeopleChip`  | `Chip`                                                                                                                                                                                                           |
| `PressedPeopleTotal` | `Text`                                                                                                                                                                                                           |
| `PinnedChantier`     | `Chip`, `Link`                                                                                                                                                                                                   |
| `RecapColumn`        | `KanbanColumn`, `Avatar`, `Badge`                                                                                                                                                                                |
| `RecapGapState`      | `EmptyState`, `Card`, `Avatar`, `Skeleton`, `Inline`, `Button`                                                                                                                                                   |
| `RecapGrid`          | `Table`, `Stack`, `Avatar`, `ProgressBar`, `Link`, `Dot`, `Text`                                                                                                                                                 |
| `RecapTotal`         | `ProgressBarPart`, `StatusLine`                                                                                                                                                                                  |
| `ShowMore`           | `Pressable`, `Text`                                                                                                                                                                                              |
| `SprintMenu`         | `Dropdown`, `DropdownMenu`, `DropdownSelect`, `DropdownSection`, `DropdownItem`, `Icon`, `Text`                                                                                                                  |
| `SprintRecap`        | `Stack`, `Inline`, `SegmentedControl`, `FieldCheckbox`, `KanbanBoard`, `IconButton`, `Button`, `Link`, `Text`, `InlineMessage`                                                                                   |
| `StatusBar`          | `ProgressBar`                                                                                                                                                                                                    |
| `StatusGroup`        | `Section`, `List`, `Dot`                                                                                                                                                                                         |
| `StatusGroups`       | None. It contains only other domain components                                                                                                                                                                   |
| `TeamView`           | `Page`, `LoadingState`, `ErrorState`                                                                                                                                                                             |
| `TeamViewHeader`     | `PageHeader`, `Tabs`, `Button`                                                                                                                                                                                   |
| `TeamViewPanel`      | None. It is the panel of a tab of `TeamViewHeader`                                                                                                                                                               |
| `TicketCard`         | `KanbanCard`, `Pressable`, `Dot`, `Text`                                                                                                                                                                         |
| `ConflictsModal`     | `Modal`, `ScrollArea`, `List`, `Stack`, `Inline`, `Heading`, `Text`, `Pressable`, `Button`, `LoadingState`, `ErrorBanner`                                                                                        |
| `MemberAvatar`       | `Avatar`                                                                                                                                                                                                         |
| `PullModal`          | `Modal`, `LoadingState`, `Button`, `ErrorBanner`                                                                                                                                                                 |
| `PushModal`          | `Modal`, `Form`, `Stack`, `ScrollArea`, `FieldSet`, `FieldRadio`, `FieldCheckbox`, `Text`, `Button`, `InlineMessage`, `LoadingState`, `ErrorBanner`                                                              |
| `PushedChanges`      | `Section`, `Card`, `ScrollArea`, `List`, `ListItem`, `Text`                                                                                                                                                      |
| `SyncDetails`        | `Section`, `Stack`, `ScrollArea`, `DescriptionList`, `List`, `Code`, `Link`, `Text`, `ButtonGroup`, `Button`, `ConfirmButton`, `InlineMessage`, `ErrorBanner`                                                    |
| `SyncWindows`        | None. It contains only other domain components                                                                                                                                                                   |
| `TeamConstellation`  | `Constellation`, `SegmentedControl`, `ProgressBarPart`, `Inline`, `Text`                                                                                                                                         |
| `TeamFolderField`    | `FieldRadio`, `FieldText`, `Code`, `Text`                                                                                                                                                                        |
| `TeamModal`          | `Modal`, `Form`, `FieldText`, `FieldSet`, `FieldCheckbox`, `ListItem`, `Text`, `Button`, `InlineMessage`, `ErrorBanner`                                                                                          |
| `TeamSettings`       | `SettingsPage`, `SettingsGroup`, `Section`, `IconTile`, `DescriptionList`, `List`, `ListItem`, `Badge`, `Link`, `Text`, `ButtonGroup`, `Button`, `ConfirmButton`, `InlineMessage`, `LoadingState`, `ErrorBanner` |

### 8.7 `shell` and `routes`

| Current file           | Shared components                                                     |
| ---------------------- | --------------------------------------------------------------------- |
| `ActiveWorkspaceGuard` | `LoadingState`, `ErrorState`                                          |
| `AppearanceSettings`   | `SettingsPage`, `SettingsGroup`, `FieldRadio`                         |
| `AppFrame`             | `AppShell`                                                            |
| `PlanningPage`         | `Page`, `SegmentedControl`                                            |
| `ScopeTickets`         | `LoadingState`, `ErrorState`                                          |
| `SidePanel`            | `Sidebar`, `SidebarSection`, `SidebarToggle`, `NavItem`, `IconButton` |
| `SidePanelLink`        | `NavItem`                                                             |
| `SidePanelSync`        | `SidebarSection`, `NavItem`                                           |
| The routes with a page | `Page`, `LoadingState`, `ErrorState`, `EmptyState`, `Text`, `Link`    |

## 9. Not in the catalog

- **Other charts, carousels, and rich text editors.** They need a decision about the product or a new dependency.
  The donut has this decision in the change `chantier-donut`, and the charts of section 6.7 with axes in `planning-charts`.
- **Components that contain a domain word**, for example `TicketCard`. They belong to the domain.
- **Variants for one screen.** Add a value to a prop only if the style guide can describe its use.

A new feature that needs another component adds it to this catalog in its own OpenSpec change.
