use ratatui::style::Color;

pub struct Palette;

impl Palette {
    // --- SKEUOMORPHIC HARDWARE TONES ---
    pub const OBSIDIAN: Color = Color::Rgb(5, 5, 8);      // Void background
    pub const GUNMETAL: Color = Color::Rgb(25, 28, 35);   // Main chassis
    pub const GRAPHITE: Color = Color::Rgb(45, 48, 55);   // Label plates
    pub const COPPER: Color   = Color::Rgb(180, 110, 50); // Headers
    pub const BRASS: Color    = Color::Rgb(220, 180, 50); // Highlights
    pub const PHOSPHOR_WHITE: Color = Color::Rgb(240, 240, 245); // Terminal text

    // --- 3 TONES OF BLUE ---

    // --- WHITE ---
    pub const WHITE: Color = Color::Rgb(255, 255, 255); // Pure white

    // --- 2 TONES OF LIGHT GREY ---
    pub const GREY_LIGHT: Color = Color::Rgb(200, 200, 210); // Light cool grey
    pub const GREY_SOFT: Color = Color::Rgb(170, 175, 190); // Soft grey

    // --- ACCENTS & GLOWS ---
    pub const GLOW: Color = Color::Rgb(0, 240, 255); // Proton Cyan
    pub const CRIMSON: Color = Color::Rgb(255, 0, 70); // Blood Oxygen
    pub const PHOSPHOR: Color = Color::Rgb(0, 255, 150); // Matrix Green

    // --- STATUS COLORS ---
    pub const SUCCESS: Color = Color::Rgb(0, 255, 150); // Success green
    pub const CYBER: Color = Color::Rgb(0, 240, 255); // Cyan for cyber

    // --- AGENT SIGNATURES ---
    pub const ARCHITECT: Color = Color::Rgb(255, 0, 255); // Pure magenta
    pub const ALCHEMY: Color = Color::Rgb(130, 255, 0); // Acidic lime
    pub const SERAPHIM: Color = Color::Rgb(255, 50, 0); // Solar flare
    pub const QA: Color = Color::Rgb(0, 100, 255); // Cobalt logic

    // --- TYPOGRAPHY ---
    pub const TEXT_BRIGHT: Color = Color::Rgb(255, 255, 255);
    pub const TEXT_NORMAL: Color = Color::Rgb(200, 205, 220);
    pub const TEXT_DIM: Color = Color::Rgb(80, 85, 110);
}
