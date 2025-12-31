//! Theme definitions for MageKit Explorer
//!
//! This module defines color constants for both light and dark themes,
//! following a consistent design system inspired by modern file managers.

use gpui::Rgba;

/// Theme color constants
pub mod theme {
    // ============================================================================
    // Base Colors
    // ============================================================================
    pub const WHITE: u32 = 0xFFFFFF;
    pub const BLACK: u32 = 0x000000;

    // ============================================================================
    // Gray Scale (10 levels) - Light Theme
    // ============================================================================
    pub const GRAY_50: u32 = 0xF9FAFB; // Lightest background
    pub const GRAY_100: u32 = 0xF3F4F6; // Light background
    pub const GRAY_200: u32 = 0xE5E7EB; // Border
    pub const GRAY_300: u32 = 0xD1D5DB; // Border hover
    pub const GRAY_400: u32 = 0x9CA3AF; // Muted text
    pub const GRAY_500: u32 = 0x6B7280; // Secondary text
    pub const GRAY_600: u32 = 0x4B5563; // Primary text
    pub const GRAY_700: u32 = 0x374151; // Dark text
    pub const GRAY_800: u32 = 0x1F2937; // Darker background
    pub const GRAY_900: u32 = 0x111827; // Darkest background

    // ============================================================================
    // Light Theme Colors
    // ============================================================================
    pub const LIGHT_BG: u32 = WHITE;
    pub const LIGHT_BG_SECONDARY: u32 = GRAY_50;
    pub const LIGHT_BG_HOVER: u32 = GRAY_100;
    pub const LIGHT_FG: u32 = GRAY_900;
    pub const LIGHT_FG_SECONDARY: u32 = GRAY_500;
    pub const LIGHT_MUTED: u32 = GRAY_400;
    pub const LIGHT_BORDER: u32 = GRAY_200;
    pub const LIGHT_BORDER_HOVER: u32 = GRAY_300;

    // Light Theme - Toolbar (Left sidebar)
    pub const LIGHT_TOOLBAR_BG: u32 = GRAY_100;
    pub const LIGHT_TOOLBAR_HOVER: u32 = GRAY_200;
    pub const LIGHT_TOOLBAR_TEXT: u32 = GRAY_600;
    pub const LIGHT_TOOLBAR_ACTIVE_BG: u32 = WHITE;
    pub const LIGHT_TOOLBAR_BORDER: u32 = GRAY_200;

    // ============================================================================
    // Dark Theme Colors
    // ============================================================================
    pub const DARK_BG: u32 = 0x1E1E1E; // Main background
    pub const DARK_BG_SECONDARY: u32 = 0x252525; // Secondary background
    pub const DARK_BG_HOVER: u32 = 0x2D2D2D; // Hover background
    pub const DARK_FG: u32 = 0xE0E0E0; // Main text
    pub const DARK_FG_SECONDARY: u32 = 0x808080; // Secondary text
    pub const DARK_MUTED: u32 = 0x606060; // Muted text
    pub const DARK_BORDER: u32 = 0x3D3D3D; // Border
    pub const DARK_BORDER_HOVER: u32 = 0x4D4D4D; // Border hover

    // Dark Theme - Toolbar (Left sidebar)
    pub const DARK_TOOLBAR_BG: u32 = 0x252525;
    pub const DARK_TOOLBAR_HOVER: u32 = 0x2D2D2D;
    pub const DARK_TOOLBAR_TEXT: u32 = 0x808080;
    pub const DARK_TOOLBAR_ACTIVE_BG: u32 = 0x3D3D3D;
    pub const DARK_TOOLBAR_BORDER: u32 = 0x3D3D3D;

    // ============================================================================
    // Accent Colors (Theme-independent)
    // ============================================================================
    pub const ACCENT: u32 = 0x3B82F6; // Blue
    pub const ACCENT_HOVER: u32 = 0x2563EB; // Darker blue
    pub const ACCENT_LIGHT: u32 = 0xDCEEFF; // Light blue background

    pub const SUCCESS: u32 = 0x10B981; // Green
    pub const WARNING: u32 = 0xF59E0B; // Orange
    pub const ERROR: u32 = 0xEF4444; // Red
    pub const INFO: u32 = 0x3B82F6; // Blue

    // ============================================================================
    // Semantic Colors (Light Theme)
    // ============================================================================
    pub const LIGHT_SUCCESS_BG: u32 = 0xD1FAE5;
    pub const LIGHT_WARNING_BG: u32 = 0xFEF3C7;
    pub const LIGHT_ERROR_BG: u32 = 0xFEE2E2;
    pub const LIGHT_INFO_BG: u32 = 0xDCEEFF;

    // ============================================================================
    // Semantic Colors (Dark Theme)
    // ============================================================================
    pub const DARK_SUCCESS_BG: u32 = 0x064E3B;
    pub const DARK_WARNING_BG: u32 = 0x78350F;
    pub const DARK_ERROR_BG: u32 = 0x7F1D1D;
    pub const DARK_INFO_BG: u32 = 0x1E3A8A;

    // ============================================================================
    // File Type Colors
    // ============================================================================
    pub const FOLDER_COLOR: u32 = 0x3B82F6; // Blue
    pub const FILE_COLOR: u32 = GRAY_500; // Gray
    pub const IMAGE_COLOR: u32 = 0x8B5CF6; // Purple
    pub const VIDEO_COLOR: u32 = 0xEC4899; // Pink
    pub const AUDIO_COLOR: u32 = 0x10B981; // Green
    pub const ARCHIVE_COLOR: u32 = 0xF59E0B; // Orange
    pub const CODE_COLOR: u32 = 0x06B6D4; // Cyan
    pub const DOCUMENT_COLOR: u32 = 0x3B82F6; // Blue
}

/// Theme mode enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggle(&self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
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

    pub fn border_hover(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_BORDER_HOVER,
            ThemeMode::Dark => theme::DARK_BORDER_HOVER,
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
    pub fn success_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_SUCCESS_BG,
            ThemeMode::Dark => theme::DARK_SUCCESS_BG,
        }
    }

    pub fn warning_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_WARNING_BG,
            ThemeMode::Dark => theme::DARK_WARNING_BG,
        }
    }

    pub fn error_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_ERROR_BG,
            ThemeMode::Dark => theme::DARK_ERROR_BG,
        }
    }

    pub fn info_bg(&self) -> u32 {
        match self.mode {
            ThemeMode::Light => theme::LIGHT_INFO_BG,
            ThemeMode::Dark => theme::DARK_INFO_BG,
        }
    }

    // Accent colors (theme-independent)
    pub fn accent(&self) -> u32 {
        theme::ACCENT
    }

    pub fn accent_hover(&self) -> u32 {
        theme::ACCENT_HOVER
    }

    pub fn success(&self) -> u32 {
        theme::SUCCESS
    }

    pub fn warning(&self) -> u32 {
        theme::WARNING
    }

    pub fn error(&self) -> u32 {
        theme::ERROR
    }

    pub fn info(&self) -> u32 {
        theme::INFO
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

/// Helper function to create Rgba with alpha
pub fn rgba(color: u32, alpha: f32) -> Rgba {
    let r = ((color >> 16) & 0xFF) as f32 / 255.0;
    let g = ((color >> 8) & 0xFF) as f32 / 255.0;
    let b = (color & 0xFF) as f32 / 255.0;
    Rgba { r, g, b, a: alpha }
}
