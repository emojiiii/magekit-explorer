# UI Improvements - Shadcn/Zinc Style

## Changes Applied

1.  **Theme Update (`theme.rs`)**
    - Updated gray scale to use Zinc palette (shadcn/ui default).
    - Adjusted Light/Dark theme tokens to use Zinc 50-950 range.
    - Improved contrast for borders and muted text.

2.  **Sidebar (`sidebar.rs`)**
    - Replaced manual `div` rendering with `gpui_component::button::Button`.
    - Used `Ghost` variant for a cleaner, modern look.
    - Updated layout to use `v_flex` with full width buttons.
    - Added **Footer Section** with "Settings" and "Collapse" buttons.
    - Replaced emojis with standard `IconName` (Folder/File/Settings/Close).

3.  **File Table (`file_table.rs`)**
    - Refactored `render_td` to use `h_flex` and `gpui_component::Icon`.
    - Added colored icons for folders (Blue) and files (Gray).
    - Improved cell padding and alignment.
    - Used monospaced font for size column.

4.  **Toolbar (`explorer/mod.rs`)**
    - Replaced manual navigation buttons with `gpui_component::button::Button` (Ghost variant).
    - Replaced filter input with a styled `div` (Fake Input) for cleaner look, avoiding state complexity but maintaining visual consistency.
    - Removed clutter (Type Filter buttons, Preview, Refresh buttons from right side).
    - Added Keyboard Shortcut `Cmd+Shift+V` for toggling View Mode (since button was removed).
    - Styled Sort Buttons using `Button` with `Secondary` variant for active state.

5.  **Global Footer (`app.rs`)**
    - Removed the bottom status bar ("Magekit Explorer").

6.  **Assets**
    - Switched to `gpui_component_assets::Assets` to fix missing icon errors.

## Next Steps

- Implement `InputState` properly to use the real `gpui_component::Input` component for the filter bar (if focus handling is needed).
- Add tooltips to toolbar buttons.
- Improve `GridView` card styling further (currently standard divs).