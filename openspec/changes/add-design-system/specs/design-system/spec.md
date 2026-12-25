# Design system

## ADDED Requirements

### Requirement: One source of design tokens

The application SHALL define its colors, text sizes, radius values, shadows, durations, curves, and layer order as tokens in `src/lib/shared/ui/theme.css`.

#### Scenario: Change of a token

- WHEN a developer changes the value of the token `accent` in `theme.css`
- THEN each element that shows the accent color uses the new value in this theme
- AND the developer changes no component

#### Scenario: Token in a component

- WHEN a component refers to `theme.css` in its style block
- THEN the component can use each token with `@apply`

### Requirement: Light theme and dark theme

The application SHALL have a light theme and a dark theme.
The application SHALL use the same layout, sizes, and components in the two themes.

#### Scenario: Screen in the light theme

- WHEN the active theme is light
- THEN each surface, text, border, and icon uses its light value
- AND no element keeps a color of the dark theme

#### Scenario: Native elements

- WHEN the active theme changes
- THEN the scroll bars, the native controls, and the title bar use the same theme

#### Scenario: Token without a light value

- WHEN a developer adds a color token without a value for the light theme
- THEN `pnpm test` fails and gives the name of the token

### Requirement: Selection of the theme

The application SHALL let the user select the theme in the settings: "System", "Light", or "Dark".
The application SHALL use "System" if the user has made no selection.

#### Scenario: Select a theme

- WHEN the user selects "Light" in the settings
- THEN the application shows the light theme immediately, without a restart

#### Scenario: Restart

- WHEN the user selects "Dark" and restarts the application
- THEN the application shows the dark theme
- AND the light theme does not appear during the start

#### Scenario: System value

- WHEN the selection is "System" and the user changes the theme of the operating system
- THEN the application changes its theme without a restart

#### Scenario: Selection different from the operating system

- WHEN the selection is "Dark" and the operating system uses its light theme
- THEN the application shows the dark theme
- AND the text of all buttons is readable

#### Scenario: Change of workspace

- WHEN the user opens a different workspace
- THEN the selection of the theme does not change

### Requirement: One accent color

The application SHALL use pink as its only accent color, for main actions, links, selected items, and markers.

#### Scenario: Default button

- WHEN the application shows a primary button
- THEN its background is `pink-600` and its text is white, in the two themes

#### Scenario: Selected day

- WHEN the user selects a day in the date picker
- THEN the day has the same pink as the primary button

### Requirement: Style guide

The repository SHALL contain a style guide in Markdown.
The guide SHALL give the rules for colors, accent, contrast, fonts, sizes, shapes, borders, depth, icons, and motion.

#### Scenario: New screen

- WHEN a developer designs a new screen
- THEN `STYLE_GUIDE.md` gives the token for each color, text size, radius, border, shadow, and duration

#### Scenario: Change of a value

- WHEN a pull request changes a token in `theme.css`
- THEN the same pull request updates the guide

### Requirement: Readable contrast

The application SHALL show text with a contrast ratio of 4.5:1 or more against its background.
The application SHALL show focus indicators and the icons of controls with a ratio of 3:1 or more.
These minimums SHALL apply to the two themes. Disabled controls are an exception.

#### Scenario: Secondary text

- WHEN the application shows secondary text on the page, on a card, or in a modal
- THEN the contrast ratio is 4.5:1 or more

#### Scenario: Error message

- WHEN the ticket list does not load and the application shows the error message
- THEN the contrast ratio of the message is 4.5:1 or more

#### Scenario: Insufficient contrast in the render

- WHEN a component on the preview page shows a text below its minimum ratio, in one of the two themes
- THEN `pnpm test:a11y` fails
- AND the message gives the element, the theme, and the ratio

#### Scenario: Token value with insufficient contrast

- WHEN a developer gives a token a value that puts an approved pair below its minimum ratio
- THEN `pnpm test` fails
- AND the message gives the theme, the pair, and its ratio

### Requirement: Button variants

The application SHALL show each standard button in one of four variants: `primary`, `secondary`, `ghost`, or `danger`.
The application SHALL use the same colors, radius, and height for all buttons with the same variant and size.

#### Scenario: Main action

- WHEN a form or a modal has one main action
- THEN the button of this action uses the variant `primary`

#### Scenario: Destructive action

- WHEN a button deletes data or removes a workspace
- THEN the button uses the variant `danger`

#### Scenario: Default variant

- WHEN a developer uses `Button` without a variant
- THEN the button uses the variant `primary` and the size `md`

#### Scenario: Color name

- WHEN a developer gives a color name to `Button`
- THEN `pnpm check` reports a type error

### Requirement: Button states

The application SHALL show a different style for the states default, hover, active, focus, disabled, and pending of a button.

#### Scenario: Disabled button

- WHEN a button is disabled
- THEN the button has a lower opacity
- AND a click has no effect

#### Scenario: Action in progress

- WHEN the action of a button is in progress and the button is in the state pending
- THEN the button keeps its width and shows a progress indicator
- AND a second click has no effect
- AND a screen reader receives the busy state

### Requirement: Icon buttons have a name

The application SHALL give an accessible name to each button that shows only an icon.

#### Scenario: Screen reader

- WHEN a screen reader reaches an icon button
- THEN it reads the name of the action

#### Scenario: Missing name

- WHEN a developer uses `IconButton` without the prop `label`
- THEN `pnpm check` reports a type error

### Requirement: Visible focus

The application SHALL show the same focus indicator on each interactive element that receives the focus from the keyboard.

#### Scenario: Keyboard navigation

- WHEN the user moves to a button, a link, a row, or a checkbox with the keyboard
- THEN the element shows an outline of 2 px in the focus color

#### Scenario: Click on a button

- WHEN the user clicks a button with the mouse
- THEN the button does not show the focus indicator

#### Scenario: Text field

- WHEN a text field receives the focus from the keyboard or the mouse
- THEN the field shows a ring in the focus color

### Requirement: Interface font

The application SHALL show its interface in Inter, from font files that it contains.
If the local file does not load, the application SHALL use Google Fonts, and then the system font.

#### Scenario: Start without a network

- WHEN the user starts the application without a network connection
- THEN the interface uses Inter

#### Scenario: Local file present

- WHEN the local font file loads
- THEN the application sends no request to Google Fonts

#### Scenario: Local file missing

- WHEN the local font file does not load and the network is available
- THEN the interface uses Inter from Google Fonts

#### Scenario: No font available

- WHEN the local file and Google Fonts are not available
- THEN the interface uses the system font and stays readable

#### Scenario: License

- WHEN a developer looks at the folder of the font files
- THEN the folder contains the text of the SIL Open Font License 1.1

### Requirement: Common base styles

The application SHALL apply the same base styles to all elements, above the reset of Tailwind.
The base styles SHALL never replace the style of a component.

#### Scenario: Element without a component

- WHEN an element has no style of its own
- THEN it uses the font, the text color, and the text size of the design system
- AND it shows the focus indicator if it receives the focus from the keyboard

#### Scenario: Component with a different style

- WHEN a component gives a value to a property of the base styles
- THEN the application uses the value of the component

### Requirement: Keyboard only

The application SHALL let the user do each action with the keyboard only.
No action SHALL need a mouse, a hover, or a drag.

#### Scenario: Create and complete a ticket

- WHEN the user has no mouse
- THEN the user can create, change, complete, move, and delete a ticket

#### Scenario: Action visible at the hover

- WHEN a row shows its actions at the hover
- THEN the row also shows them when it receives the focus from the keyboard

#### Scenario: Pattern of a component

- WHEN the user operates a shared component with the keyboard
- THEN the component uses the keys of section 2.4 of the component catalog

#### Scenario: Component without its keys

- WHEN a shared component does not react to one of its keys
- THEN `pnpm test:a11y` fails and gives the component and the key

### Requirement: Alternative to a drag

The application SHALL give an action without a drag for each action that uses a drag.

#### Scenario: Move a card with a menu

- WHEN the user opens the menu of a board card
- THEN the menu contains an action that moves the card to each other column

#### Scenario: Move a ticket in a list

- WHEN the user opens the menu of a ticket in a list that the user can reorder
- THEN the menu contains the actions that change its position

### Requirement: Focus management

The application SHALL keep the focus in a logical place after each action.
The application SHALL never prevent the user from moving the focus out of an element, except in a modal that the user can close.

#### Scenario: Close a floating element

- WHEN the user closes a modal, a menu, or a popover
- THEN the focus goes back to the element that opened it

#### Scenario: Delete an element

- WHEN the user deletes an element of a list with the keyboard
- THEN the focus goes to the next element, or to the previous element if there is no next element

#### Scenario: Focus in a modal

- WHEN a modal is open and the user presses Tab
- THEN the focus stays in the modal
- AND Escape closes the modal, or asks for a confirmation

#### Scenario: Change of page

- WHEN the user opens another page with the keyboard
- THEN the focus goes to the title of the new page

### Requirement: Reduced motion

The application SHALL stop its transitions and animations if the user prefers reduced motion.

#### Scenario: Open a modal with reduced motion

- WHEN the user prefers reduced motion and opens a modal
- THEN the modal appears immediately at its final position

#### Scenario: Loading with reduced motion

- WHEN the user prefers reduced motion and the application loads data
- THEN the application shows a text that tells the user about the loading

#### Scenario: New animation

- WHEN a developer adds a transition to a component without a rule for reduced motion
- THEN the transition also stops if the user prefers reduced motion

### Requirement: Consistent messages

The application SHALL show inline messages with one component and three tones: `info`, `warning`, and `danger`.

#### Scenario: Load error in two screens

- WHEN the ticket list and the board cannot load the tickets
- THEN the two screens show the error with the same style

#### Scenario: Message for a screen reader

- WHEN a message with the tone `danger` appears
- THEN a screen reader announces it

### Requirement: State not shown by color alone

The application SHALL show each state with a text or an icon in addition to its color.

#### Scenario: Badge

- WHEN the application shows the badge of an urgent ticket
- THEN the badge contains a word that gives the state

#### Scenario: Progress of a chantier

- WHEN the application shows the progress of a chantier in the color of this chantier
- THEN a text near the bar or the donut also describes this progress

#### Scenario: Invalid field

- WHEN the value of a field is invalid
- THEN the field shows the danger border
- AND a message gives the reason

### Requirement: Shared components stay independent of the domains

The application SHALL keep the design system in `src/lib/shared/ui/`, without an import or a name of a domain.

#### Scenario: Notion color

- WHEN a ticket has a link to a Notion page with a red status
- THEN the module `core/integrations` selects the token `hue-red`
- AND `shared/ui/` contains no reference to Notion

#### Scenario: Color of a tag or a chantier

- WHEN the user selects a color for a tag or a chantier
- THEN the application shows this exact color in the two themes
- AND the application does not use this color for text
- AND this color is not a token

### Requirement: Classes for placement only

Outside `src/lib/shared/ui/`, the code of the application SHALL use classes only for the placement of the elements.
The appearance SHALL come from the shared components and their props.

#### Scenario: Placement class

- WHEN a domain component uses `flex gap-2` on a `div`
- THEN `pnpm test` succeeds

#### Scenario: Appearance class

- WHEN a domain component uses `rounded-lg`, `p-4`, or `font-medium`
- THEN `pnpm test` fails
- AND the message gives the file, the line, and the class

#### Scenario: Appearance class on a shared component

- WHEN a domain component gives the class `bg-accent` to `Button`
- THEN `pnpm test` fails

#### Scenario: Style block

- WHEN a file outside `shared/ui/` contains a `<style>` block
- THEN `pnpm test` fails

#### Scenario: Position from data

- WHEN a component gives a position or a size from its data with the attribute `style:`
- THEN `pnpm test` succeeds

### Requirement: Complete component catalog

The application SHALL have a shared component for each entry of the component catalog.
This rule also applies to the entries without a current use.

#### Scenario: Component for a future feature

- WHEN a developer starts a feature that needs a switch, a drawer, or a timeline
- THEN the component exists in `shared/ui/`
- AND the preview page shows it in the two themes

#### Scenario: Missing appearance

- WHEN a feature needs an appearance that no component gives
- THEN its OpenSpec change adds a prop or a component to the catalog
- AND the domain contains no appearance class

#### Scenario: Component without a preview

- WHEN a component exists in `shared/ui/` and the preview page does not show it
- THEN `pnpm test` fails and gives the name of the component

### Requirement: Component levels

The shared components SHALL have five levels, in this order: behaviors, atoms, wrappers, molecules, and organisms.
A component SHALL import only components of its own level or of a level before it.

#### Scenario: Incorrect import

- WHEN an atom imports a molecule
- THEN `pnpm test` fails and gives the two files

### Requirement: Automatic check of the rules

The application SHALL have a test that rejects the styles that do not use the tokens.
The test rejects raw palette colors, literal colors, arbitrary text sizes, and arbitrary radius values.
It also rejects `dark:` variants and components that read the theme of the operating system. Outside `shared/ui/`, it rejects the appearance classes, the style blocks, and the forbidden raw elements.

#### Scenario: Raw color in a new file

- WHEN a developer adds a component that contains `text-slate-400`
- THEN `pnpm test` fails
- AND the message gives the file, the line, and the class

#### Scenario: Composite control

- WHEN a domain contains a raw `<button>` for a complete row
- THEN `pnpm test` fails
- AND the message tells the developer to use `Pressable`

### Requirement: Preview page for developers

The application SHALL have a preview page in development.
The page SHALL show each token and each shared component, with its variants and states.

#### Scenario: Preview in development

- WHEN a developer starts `pnpm dev` and opens `/design-system` in a browser
- THEN the page shows the tokens and the components in the theme that the developer selects
- AND the page needs no Tauri backend

#### Scenario: Search of a component

- WHEN the developer writes a part of the name of a component in the search
- THEN the side panel shows only the previews that show this component

#### Scenario: Address of a component

- WHEN the developer selects a component in the side panel
- THEN the page shows only this component, and its address opens it again

#### Scenario: Preview in production

- WHEN a user has the production application
- THEN no link goes to the preview page
- AND the address `/design-system` shows the "not found" page
