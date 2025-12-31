//! Theme definitions for MageKit Explorer
//!
//! This module defines color constants for both light and dark themes,
//! following a consistent design system inspired by modern file managers.

use gpui::Rgba;
pub use gpui_component::theme::ThemeMode;

/// Theme color constants
pub mod theme {
    // ============================================================================
    // Gray Scale (Zinc) - Light Theme
    // ============================================================================
    pub const GRAY_50: u32 = 0xFAFAFA;
    pub const GRAY_100: u32 = 0xF4F4F5;
    pub const GRAY_200: u32 = 0xE4E4E7;
    pub const GRAY_400: u32 = 0xA1A1AA;
    pub const GRAY_500: u32 = 0x71717A;
    pub const GRAY_700: u32 = 0x3F3F46;
    pub const GRAY_900: u32 = 0x18181B;

    // ============================================================================
    // Light Theme Colors
    // ============================================================================
    pub const LIGHT_BG: u32 = 0xFFFFFF;
    pub const LIGHT_BG_SECONDARY: u32 = GRAY_50;
    pub const LIGHT_BG_HOVER: u32 = GRAY_100;
    pub const LIGHT_FG: u32 = GRAY_900;
    pub const LIGHT_FG_SECONDARY: u32 = GRAY_500;
    pub const LIGHT_MUTED: u32 = GRAY_400;
    pub const LIGHT_BORDER: u32 = GRAY_200;

    // Light Theme - Toolbar (Left sidebar)
    pub const LIGHT_TOOLBAR_BG: u32 = GRAY_50;
    pub const LIGHT_TOOLBAR_HOVER: u32 = GRAY_100;
    pub const LIGHT_TOOLBAR_TEXT: u32 = GRAY_700;
    pub const LIGHT_TOOLBAR_ACTIVE_BG: u32 = GRAY_200;
    pub const LIGHT_TOOLBAR_BORDER: u32 = GRAY_200;

    // ============================================================================
    // Dark Theme Colors
    // ============================================================================
    pub const DARK_BG: u32 = 0x09090B; // Zinc 950
    pub const DARK_BG_SECONDARY: u32 = 0x18181B; // Zinc 900
    pub const DARK_BG_HOVER: u32 = 0x27272A; // Zinc 800
    pub const DARK_FG: u32 = 0xFAFAFA; // Zinc 50
    pub const DARK_FG_SECONDARY: u32 = 0xA1A1AA; // Zinc 400
    pub const DARK_MUTED: u32 = 0x71717A; // Zinc 500
    pub const DARK_BORDER: u32 = 0x27272A; // Zinc 800

    // Dark Theme - Toolbar (Left sidebar)
    pub const DARK_TOOLBAR_BG: u32 = 0x09090B; // Zinc 950
    pub const DARK_TOOLBAR_HOVER: u32 = 0x27272A;
    pub const DARK_TOOLBAR_TEXT: u32 = 0xA1A1AA;
    pub const DARK_TOOLBAR_ACTIVE_BG: u32 = 0x27272A;
    pub const DARK_TOOLBAR_BORDER: u32 = 0x27272A;

    // ============================================================================
    // Semantic Colors (Light Theme)
    // ============================================================================
    pub const LIGHT_ERROR_BG: u32 = 0xFEE2E2;

    // ============================================================================
    // Semantic Colors (Dark Theme)
    // ============================================================================
    pub const DARK_ERROR_BG: u32 = 0x7F1D1D;

    // ============================================================================
    // Accent Colors (Theme-independent)
    // ============================================================================
    pub const ACCENT: u32 = 0x3B82F6; // Blue
    pub const ERROR: u32 = 0xEF4444; // Red
}

/// Theme colors struct that adapts to the current theme mode
#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub mode: ThemeMode,
}

impl ThemeColors {
    pub fn new(mode: ThemeMode) -> Self {
        Self { mode }
    }

    // Background colors
    pub fn bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_BG,
            ThemeMode::Dark => theme::DARK_BG,
        }
    }

    pub fn bg_secondary(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_BG_SECONDARY,
            ThemeMode::Dark => theme::DARK_BG_SECONDARY,
        }
    }

    pub fn bg_hover(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_BG_HOVER,
            ThemeMode::Dark => theme::DARK_BG_HOVER,
        }
    }

    // Foreground colors
    pub fn fg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_FG,
            ThemeMode::Dark => theme::DARK_FG,
        }
    }

    pub fn fg_secondary(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_FG_SECONDARY,
            ThemeMode::Dark => theme::DARK_FG_SECONDARY,
        }
    }

    pub fn muted(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_MUTED,
            ThemeMode::Dark => theme::DARK_MUTED,
        }
    }

    // Border colors
    pub fn border(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_BORDER,
            ThemeMode::Dark => theme::DARK_BORDER,
        }
    }

    // Toolbar colors
    pub fn toolbar_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_TOOLBAR_BG,
            ThemeMode::Dark => theme::DARK_TOOLBAR_BG,
        }
    }

    pub fn toolbar_hover(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_TOOLBAR_HOVER,
            ThemeMode::Dark => theme::DARK_TOOLBAR_HOVER,
        }
    }

    pub fn toolbar_text(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_TOOLBAR_TEXT,
            ThemeMode::Dark => theme::DARK_TOOLBAR_TEXT,
        }
    }

    pub fn toolbar_active_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_TOOLBAR_ACTIVE_BG,
            ThemeMode::Dark => theme::DARK_TOOLBAR_ACTIVE_BG,
        }
    }

    pub fn toolbar_border(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_TOOLBAR_BORDER,
            ThemeMode::Dark => theme::DARK_TOOLBAR_BORDER,
        }
    }

    // Semantic colors
    pub fn error_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_ERROR_BG,
            ThemeMode::Dark => theme::DARK_ERROR_BG,
        }
    }

    // Accent colors (theme-independent)
    pub fn accent(&self) -> u32 {
        theme::ACCENT
    }

    pub fn error(&self) -> u32 {
        theme::ERROR
    }
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::new(ThemeMode::Dark)
    }
}

/// Helper function to convert u32 color to Rgba
pub fn rgb(color: u32) -> Rgba {
    let r = ((color >> 16) & 0xFF) as f32 / 255.0;
    let g = ((color >> 8) & 0xFF) as f32 / 255.0;
    let b = (color & 0xFF) as f32 / 255.0;
    Rgba { r, g, b, a: 1.0 }
}
