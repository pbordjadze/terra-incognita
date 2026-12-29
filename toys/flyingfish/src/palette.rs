//! The paints: a short list, as a studio short of jars had (and as a poster printer's few screens). Linear
//! colour isn't used here: these are the sheet's own values, as the camera's shader reads them.

const fn c(r: u8, g: u8, b: u8) -> [f32; 3] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

pub const INK: [f32; 3] = c(28, 24, 22);
pub const CARD: [f32; 3] = c(238, 226, 196);
pub const SKY_LOW: [f32; 3] = c(240, 208, 150);
pub const SUN: [f32; 3] = c(226, 120, 52);
pub const SUN_PALE: [f32; 3] = c(246, 196, 96);
pub const CLOUD: [f32; 3] = c(248, 240, 222);
pub const COAST: [f32; 3] = c(120, 140, 106);
pub const COAST_FAR: [f32; 3] = c(160, 170, 140);
pub const FAR_SEA: [f32; 3] = c(74, 150, 156);
pub const FAR_SEA_DASH: [f32; 3] = c(156, 206, 196);
pub const SEA_TOP: [f32; 3] = c(36, 108, 150);
/// the lit water at the top of a swell, where a tail dropped in flies on faster
pub const CREST_LIT: [f32; 3] = c(118, 196, 190);
pub const SEA: [f32; 3] = c(28, 70, 118);
pub const SEA_DEEP: [f32; 3] = c(22, 50, 92);
pub const SHAFT: [f32; 3] = c(44, 92, 140);
pub const FOAM: [f32; 3] = c(246, 240, 226);
pub const WEED: [f32; 3] = c(176, 128, 44);
pub const FISH_BACK: [f32; 3] = c(40, 58, 140);
pub const FISH_BELLY: [f32; 3] = c(214, 220, 222);
pub const FISH_FIN: [f32; 3] = c(170, 196, 214);
pub const FISH_FIN_DARK: [f32; 3] = c(52, 72, 128);
pub const EYE_WHITE: [f32; 3] = c(250, 246, 236);
pub const MAHI_GOLD: [f32; 3] = c(222, 194, 52);
pub const MAHI_BACK: [f32; 3] = c(40, 132, 96);
pub const MAHI_FIN: [f32; 3] = c(38, 96, 160);
pub const MAHI_SPOT: [f32; 3] = c(52, 104, 178);
pub const MAHI_MOUTH: [f32; 3] = c(150, 40, 40);
pub const BIRD_BLACK: [f32; 3] = c(34, 30, 34);
pub const BIRD_BILL: [f32; 3] = c(150, 150, 150);
pub const BIRD_POUCH: [f32; 3] = c(206, 52, 40);
pub const FLOAT_RED: [f32; 3] = c(206, 60, 44);
pub const FLAG_WHITE: [f32; 3] = c(244, 238, 222);
pub const POLE: [f32; 3] = c(110, 84, 60);
