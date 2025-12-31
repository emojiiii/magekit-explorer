# UI Fixes - Visibility and Layout

## Sidebar Visibility Fix
- The sidebar items were invisible because `Ghost` buttons defaulted to dark text on dark background (due to `gpui-component` theme mismatch).
- **Fix:** Replaced `Button` usage in `Sidebar` with manual `div` implementation that mimics button behavior but forces `.text_color(rgb(theme.fg()))`.
- This ensures high contrast (white text on dark background) regardless of global theme defaults.

## Sidebar Footer
- Sidebar footer was missing because `Sidebar` component wasn't correctly implementing the footer logic in `into_element` or was using invisible buttons.
- **Fix:** Implemented footer manually with `div`s, including "Settings", "Theme Toggle", and "Collapse".
- Forced text color and border color to ensure visibility.

## Layout & Cleanup
- Removed clutter from filter input row (right-side buttons).
- Ensured Filter Input uses correct colors.
- Removed global footer ("Magekit Explorer").
- Removed emojis in favor of `IconName`.

## Features
- **Sidebar Collapse:** Fully working toggle button.
- **Theme Toggle:** Fully working toggle button (Dark/Light).
