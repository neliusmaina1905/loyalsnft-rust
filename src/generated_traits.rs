use crate::metadata::NftMetadata;
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq, Eq)] pub struct TraitRule { pub key: &'static str, pub value: &'static str, pub rarity_score: u32, pub liquidity_score: u32, pub visual_score: u32 }
pub fn trait_rule_catalog() -> Vec<TraitRule> { vec![
    TraitRule { key: "Background", value: "Blue0", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple0", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar0", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red0", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange0", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar0", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green0", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal0", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel0", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold0", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void0", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro0", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver0", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon0", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal0", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black0", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal0", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost0", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White0", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber0", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue1", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple1", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar1", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red1", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange1", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar1", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green1", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal1", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel1", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold1", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void1", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro1", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver1", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon1", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal1", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black1", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal1", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost1", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White1", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber1", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue2", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple2", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar2", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red2", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange2", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar2", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green2", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal2", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel2", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold2", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void2", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro2", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver2", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon2", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal2", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black2", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal2", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost2", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White2", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber2", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue3", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple3", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar3", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red3", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange3", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar3", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green3", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal3", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel3", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold3", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void3", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro3", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver3", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon3", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal3", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black3", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal3", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost3", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White3", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber3", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue4", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple4", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar4", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red4", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange4", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar4", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green4", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal4", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel4", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold4", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void4", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro4", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver4", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon4", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal4", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black4", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal4", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost4", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White4", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber4", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue5", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple5", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar5", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red5", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange5", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar5", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green5", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal5", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel5", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold5", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void5", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro5", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver5", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon5", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal5", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black5", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal5", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost5", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White5", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber5", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue6", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple6", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar6", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red6", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange6", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar6", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green6", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal6", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel6", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold6", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void6", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro6", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver6", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon6", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal6", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black6", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal6", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost6", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White6", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber6", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue7", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple7", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar7", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red7", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange7", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar7", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green7", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal7", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel7", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold7", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void7", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro7", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver7", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon7", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal7", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black7", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal7", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost7", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White7", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber7", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue8", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple8", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar8", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red8", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange8", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar8", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green8", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal8", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel8", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold8", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void8", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro8", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver8", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon8", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal8", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black8", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal8", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost8", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White8", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber8", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue9", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple9", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar9", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red9", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange9", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar9", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green9", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal9", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel9", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold9", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void9", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro9", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver9", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon9", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal9", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black9", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal9", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost9", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White9", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber9", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue10", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple10", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar10", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red10", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange10", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar10", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green10", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal10", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel10", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold10", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void10", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro10", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver10", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon10", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal10", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black10", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal10", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost10", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White10", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber10", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue11", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple11", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar11", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red11", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange11", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar11", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green11", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal11", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel11", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold11", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void11", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro11", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver11", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon11", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal11", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black11", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal11", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost11", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White11", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber11", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue12", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple12", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar12", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red12", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange12", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar12", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green12", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal12", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel12", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold12", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void12", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro12", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver12", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon12", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal12", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black12", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal12", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost12", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White12", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber12", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue13", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple13", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar13", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red13", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange13", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar13", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green13", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal13", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel13", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold13", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void13", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro13", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver13", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon13", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal13", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black13", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal13", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost13", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White13", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber13", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue14", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple14", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar14", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red14", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange14", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar14", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green14", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal14", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel14", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold14", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void14", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro14", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver14", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon14", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal14", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black14", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal14", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost14", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White14", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber14", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue15", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple15", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar15", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red15", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange15", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar15", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green15", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal15", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel15", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold15", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void15", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro15", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver15", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon15", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal15", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black15", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal15", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost15", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White15", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber15", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue16", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple16", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar16", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red16", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange16", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar16", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green16", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal16", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel16", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold16", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void16", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro16", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver16", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon16", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal16", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black16", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal16", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost16", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White16", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber16", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue17", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple17", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar17", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red17", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange17", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar17", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green17", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal17", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel17", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold17", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void17", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro17", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver17", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon17", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal17", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black17", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal17", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost17", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White17", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber17", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue18", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple18", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar18", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red18", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange18", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar18", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green18", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal18", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel18", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold18", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void18", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro18", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver18", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon18", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal18", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black18", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal18", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost18", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White18", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber18", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue19", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple19", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar19", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red19", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange19", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar19", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green19", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal19", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel19", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold19", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void19", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro19", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver19", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon19", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal19", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black19", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal19", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost19", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White19", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber19", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue20", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple20", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar20", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red20", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange20", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar20", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green20", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal20", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel20", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold20", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void20", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro20", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver20", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon20", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal20", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black20", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal20", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost20", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White20", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber20", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue21", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple21", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar21", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red21", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange21", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar21", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green21", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal21", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel21", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold21", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void21", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro21", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver21", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon21", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal21", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black21", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal21", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost21", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White21", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber21", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue22", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple22", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar22", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red22", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange22", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar22", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green22", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal22", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel22", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold22", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void22", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro22", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver22", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon22", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal22", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black22", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal22", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost22", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White22", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber22", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue23", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple23", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar23", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red23", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange23", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar23", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green23", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal23", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel23", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold23", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void23", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro23", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver23", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon23", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal23", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black23", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal23", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost23", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White23", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber23", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue24", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple24", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar24", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red24", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange24", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar24", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green24", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal24", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel24", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold24", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void24", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro24", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver24", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon24", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal24", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black24", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal24", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost24", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White24", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber24", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue25", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple25", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar25", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red25", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange25", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar25", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green25", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal25", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel25", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold25", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void25", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro25", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver25", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon25", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal25", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black25", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal25", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost25", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White25", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber25", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue26", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple26", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar26", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red26", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange26", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar26", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green26", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal26", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel26", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold26", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void26", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro26", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver26", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon26", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal26", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black26", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal26", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost26", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White26", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber26", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue27", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple27", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar27", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red27", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange27", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar27", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green27", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal27", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel27", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold27", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void27", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro27", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver27", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon27", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal27", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black27", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal27", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost27", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White27", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber27", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue28", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple28", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar28", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red28", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange28", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar28", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green28", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal28", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel28", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold28", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void28", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro28", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver28", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon28", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal28", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black28", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal28", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost28", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White28", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber28", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue29", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple29", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar29", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red29", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange29", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar29", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green29", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal29", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel29", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold29", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void29", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro29", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver29", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon29", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal29", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black29", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal29", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost29", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White29", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber29", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue30", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple30", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar30", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red30", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange30", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar30", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green30", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal30", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel30", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold30", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void30", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro30", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver30", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon30", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal30", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black30", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal30", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost30", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White30", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber30", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue31", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple31", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar31", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red31", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange31", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar31", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green31", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal31", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel31", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold31", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void31", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro31", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver31", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon31", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal31", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black31", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal31", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost31", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White31", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber31", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue32", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple32", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar32", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red32", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange32", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar32", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green32", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal32", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel32", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold32", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void32", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro32", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver32", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon32", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal32", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black32", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal32", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost32", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White32", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber32", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue33", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple33", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar33", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red33", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange33", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar33", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green33", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal33", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel33", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold33", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void33", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro33", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver33", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon33", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal33", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black33", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal33", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost33", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White33", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber33", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue34", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple34", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar34", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red34", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange34", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar34", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green34", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal34", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel34", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold34", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void34", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro34", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver34", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon34", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal34", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black34", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal34", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost34", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White34", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber34", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue35", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple35", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar35", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red35", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange35", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar35", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green35", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal35", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel35", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold35", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void35", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro35", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver35", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon35", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal35", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black35", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal35", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost35", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White35", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber35", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue36", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple36", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar36", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red36", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange36", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar36", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green36", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal36", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel36", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold36", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void36", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro36", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver36", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon36", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal36", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black36", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal36", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost36", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White36", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber36", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue37", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple37", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar37", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red37", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange37", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar37", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green37", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal37", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel37", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold37", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void37", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro37", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver37", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon37", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal37", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black37", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal37", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost37", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White37", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber37", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue38", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple38", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar38", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red38", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange38", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar38", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green38", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal38", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel38", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold38", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void38", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro38", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver38", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon38", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal38", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black38", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal38", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost38", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White38", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber38", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue39", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple39", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar39", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red39", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange39", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar39", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green39", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal39", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel39", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold39", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void39", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro39", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver39", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon39", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal39", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black39", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal39", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost39", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White39", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber39", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
    TraitRule { key: "Background", value: "Blue40", rarity_score: 0, liquidity_score: 0, visual_score: 0 },
    TraitRule { key: "Body", value: "Purple40", rarity_score: 37, liquidity_score: 19, visual_score: 11 },
    TraitRule { key: "Eyes", value: "Solar40", rarity_score: 74, liquidity_score: 38, visual_score: 22 },
    TraitRule { key: "Mouth", value: "Red40", rarity_score: 11, liquidity_score: 57, visual_score: 33 },
    TraitRule { key: "Hat", value: "Orange40", rarity_score: 48, liquidity_score: 76, visual_score: 44 },
    TraitRule { key: "Clothes", value: "Lunar40", rarity_score: 85, liquidity_score: 95, visual_score: 55 },
    TraitRule { key: "Accessory", value: "Green40", rarity_score: 22, liquidity_score: 14, visual_score: 66 },
    TraitRule { key: "Weapon", value: "Teal40", rarity_score: 59, liquidity_score: 33, visual_score: 77 },
    TraitRule { key: "Aura", value: "Pixel40", rarity_score: 96, liquidity_score: 52, visual_score: 88 },
    TraitRule { key: "Frame", value: "Gold40", rarity_score: 33, liquidity_score: 71, visual_score: 99 },
    TraitRule { key: "Rarity", value: "Void40", rarity_score: 70, liquidity_score: 90, visual_score: 10 },
    TraitRule { key: "Edition", value: "Retro40", rarity_score: 7, liquidity_score: 9, visual_score: 21 },
    TraitRule { key: "Artist", value: "Silver40", rarity_score: 44, liquidity_score: 28, visual_score: 32 },
    TraitRule { key: "Season", value: "Neon40", rarity_score: 81, liquidity_score: 47, visual_score: 43 },
    TraitRule { key: "Chain", value: "Royal40", rarity_score: 18, liquidity_score: 66, visual_score: 54 },
    TraitRule { key: "Texture", value: "Black40", rarity_score: 55, liquidity_score: 85, visual_score: 65 },
    TraitRule { key: "Companion", value: "Crystal40", rarity_score: 92, liquidity_score: 4, visual_score: 76 },
    TraitRule { key: "Effect", value: "Ghost40", rarity_score: 29, liquidity_score: 23, visual_score: 87 },
    TraitRule { key: "Badge", value: "White40", rarity_score: 66, liquidity_score: 42, visual_score: 98 },
    TraitRule { key: "Mood", value: "Cyber40", rarity_score: 3, liquidity_score: 61, visual_score: 9 },
    TraitRule { key: "Background", value: "Blue41", rarity_score: 40, liquidity_score: 80, visual_score: 20 },
    TraitRule { key: "Body", value: "Purple41", rarity_score: 77, liquidity_score: 99, visual_score: 31 },
    TraitRule { key: "Eyes", value: "Solar41", rarity_score: 14, liquidity_score: 18, visual_score: 42 },
    TraitRule { key: "Mouth", value: "Red41", rarity_score: 51, liquidity_score: 37, visual_score: 53 },
    TraitRule { key: "Hat", value: "Orange41", rarity_score: 88, liquidity_score: 56, visual_score: 64 },
    TraitRule { key: "Clothes", value: "Lunar41", rarity_score: 25, liquidity_score: 75, visual_score: 75 },
    TraitRule { key: "Accessory", value: "Green41", rarity_score: 62, liquidity_score: 94, visual_score: 86 },
    TraitRule { key: "Weapon", value: "Teal41", rarity_score: 99, liquidity_score: 13, visual_score: 97 },
    TraitRule { key: "Aura", value: "Pixel41", rarity_score: 36, liquidity_score: 32, visual_score: 8 },
    TraitRule { key: "Frame", value: "Gold41", rarity_score: 73, liquidity_score: 51, visual_score: 19 },
    TraitRule { key: "Rarity", value: "Void41", rarity_score: 10, liquidity_score: 70, visual_score: 30 },
    TraitRule { key: "Edition", value: "Retro41", rarity_score: 47, liquidity_score: 89, visual_score: 41 },
    TraitRule { key: "Artist", value: "Silver41", rarity_score: 84, liquidity_score: 8, visual_score: 52 },
    TraitRule { key: "Season", value: "Neon41", rarity_score: 21, liquidity_score: 27, visual_score: 63 },
    TraitRule { key: "Chain", value: "Royal41", rarity_score: 58, liquidity_score: 46, visual_score: 74 },
    TraitRule { key: "Texture", value: "Black41", rarity_score: 95, liquidity_score: 65, visual_score: 85 },
    TraitRule { key: "Companion", value: "Crystal41", rarity_score: 32, liquidity_score: 84, visual_score: 96 },
    TraitRule { key: "Effect", value: "Ghost41", rarity_score: 69, liquidity_score: 3, visual_score: 7 },
    TraitRule { key: "Badge", value: "White41", rarity_score: 6, liquidity_score: 22, visual_score: 18 },
    TraitRule { key: "Mood", value: "Cyber41", rarity_score: 43, liquidity_score: 41, visual_score: 29 },
    TraitRule { key: "Background", value: "Blue42", rarity_score: 80, liquidity_score: 60, visual_score: 40 },
    TraitRule { key: "Body", value: "Purple42", rarity_score: 17, liquidity_score: 79, visual_score: 51 },
    TraitRule { key: "Eyes", value: "Solar42", rarity_score: 54, liquidity_score: 98, visual_score: 62 },
    TraitRule { key: "Mouth", value: "Red42", rarity_score: 91, liquidity_score: 17, visual_score: 73 },
    TraitRule { key: "Hat", value: "Orange42", rarity_score: 28, liquidity_score: 36, visual_score: 84 },
    TraitRule { key: "Clothes", value: "Lunar42", rarity_score: 65, liquidity_score: 55, visual_score: 95 },
    TraitRule { key: "Accessory", value: "Green42", rarity_score: 2, liquidity_score: 74, visual_score: 6 },
    TraitRule { key: "Weapon", value: "Teal42", rarity_score: 39, liquidity_score: 93, visual_score: 17 },
    TraitRule { key: "Aura", value: "Pixel42", rarity_score: 76, liquidity_score: 12, visual_score: 28 },
    TraitRule { key: "Frame", value: "Gold42", rarity_score: 13, liquidity_score: 31, visual_score: 39 },
    TraitRule { key: "Rarity", value: "Void42", rarity_score: 50, liquidity_score: 50, visual_score: 50 },
    TraitRule { key: "Edition", value: "Retro42", rarity_score: 87, liquidity_score: 69, visual_score: 61 },
    TraitRule { key: "Artist", value: "Silver42", rarity_score: 24, liquidity_score: 88, visual_score: 72 },
    TraitRule { key: "Season", value: "Neon42", rarity_score: 61, liquidity_score: 7, visual_score: 83 },
    TraitRule { key: "Chain", value: "Royal42", rarity_score: 98, liquidity_score: 26, visual_score: 94 },
    TraitRule { key: "Texture", value: "Black42", rarity_score: 35, liquidity_score: 45, visual_score: 5 },
    TraitRule { key: "Companion", value: "Crystal42", rarity_score: 72, liquidity_score: 64, visual_score: 16 },
    TraitRule { key: "Effect", value: "Ghost42", rarity_score: 9, liquidity_score: 83, visual_score: 27 },
    TraitRule { key: "Badge", value: "White42", rarity_score: 46, liquidity_score: 2, visual_score: 38 },
    TraitRule { key: "Mood", value: "Cyber42", rarity_score: 83, liquidity_score: 21, visual_score: 49 },
    TraitRule { key: "Background", value: "Blue43", rarity_score: 20, liquidity_score: 40, visual_score: 60 },
    TraitRule { key: "Body", value: "Purple43", rarity_score: 57, liquidity_score: 59, visual_score: 71 },
    TraitRule { key: "Eyes", value: "Solar43", rarity_score: 94, liquidity_score: 78, visual_score: 82 },
    TraitRule { key: "Mouth", value: "Red43", rarity_score: 31, liquidity_score: 97, visual_score: 93 },
    TraitRule { key: "Hat", value: "Orange43", rarity_score: 68, liquidity_score: 16, visual_score: 4 },
    TraitRule { key: "Clothes", value: "Lunar43", rarity_score: 5, liquidity_score: 35, visual_score: 15 },
    TraitRule { key: "Accessory", value: "Green43", rarity_score: 42, liquidity_score: 54, visual_score: 26 },
    TraitRule { key: "Weapon", value: "Teal43", rarity_score: 79, liquidity_score: 73, visual_score: 37 },
    TraitRule { key: "Aura", value: "Pixel43", rarity_score: 16, liquidity_score: 92, visual_score: 48 },
    TraitRule { key: "Frame", value: "Gold43", rarity_score: 53, liquidity_score: 11, visual_score: 59 },
    TraitRule { key: "Rarity", value: "Void43", rarity_score: 90, liquidity_score: 30, visual_score: 70 },
    TraitRule { key: "Edition", value: "Retro43", rarity_score: 27, liquidity_score: 49, visual_score: 81 },
    TraitRule { key: "Artist", value: "Silver43", rarity_score: 64, liquidity_score: 68, visual_score: 92 },
    TraitRule { key: "Season", value: "Neon43", rarity_score: 1, liquidity_score: 87, visual_score: 3 },
    TraitRule { key: "Chain", value: "Royal43", rarity_score: 38, liquidity_score: 6, visual_score: 14 },
    TraitRule { key: "Texture", value: "Black43", rarity_score: 75, liquidity_score: 25, visual_score: 25 },
    TraitRule { key: "Companion", value: "Crystal43", rarity_score: 12, liquidity_score: 44, visual_score: 36 },
    TraitRule { key: "Effect", value: "Ghost43", rarity_score: 49, liquidity_score: 63, visual_score: 47 },
    TraitRule { key: "Badge", value: "White43", rarity_score: 86, liquidity_score: 82, visual_score: 58 },
    TraitRule { key: "Mood", value: "Cyber43", rarity_score: 23, liquidity_score: 1, visual_score: 69 },
    TraitRule { key: "Background", value: "Blue44", rarity_score: 60, liquidity_score: 20, visual_score: 80 },
    TraitRule { key: "Body", value: "Purple44", rarity_score: 97, liquidity_score: 39, visual_score: 91 },
    TraitRule { key: "Eyes", value: "Solar44", rarity_score: 34, liquidity_score: 58, visual_score: 2 },
    TraitRule { key: "Mouth", value: "Red44", rarity_score: 71, liquidity_score: 77, visual_score: 13 },
    TraitRule { key: "Hat", value: "Orange44", rarity_score: 8, liquidity_score: 96, visual_score: 24 },
    TraitRule { key: "Clothes", value: "Lunar44", rarity_score: 45, liquidity_score: 15, visual_score: 35 },
    TraitRule { key: "Accessory", value: "Green44", rarity_score: 82, liquidity_score: 34, visual_score: 46 },
    TraitRule { key: "Weapon", value: "Teal44", rarity_score: 19, liquidity_score: 53, visual_score: 57 },
    TraitRule { key: "Aura", value: "Pixel44", rarity_score: 56, liquidity_score: 72, visual_score: 68 },
    TraitRule { key: "Frame", value: "Gold44", rarity_score: 93, liquidity_score: 91, visual_score: 79 },
    TraitRule { key: "Rarity", value: "Void44", rarity_score: 30, liquidity_score: 10, visual_score: 90 },
    TraitRule { key: "Edition", value: "Retro44", rarity_score: 67, liquidity_score: 29, visual_score: 1 },
    TraitRule { key: "Artist", value: "Silver44", rarity_score: 4, liquidity_score: 48, visual_score: 12 },
    TraitRule { key: "Season", value: "Neon44", rarity_score: 41, liquidity_score: 67, visual_score: 23 },
    TraitRule { key: "Chain", value: "Royal44", rarity_score: 78, liquidity_score: 86, visual_score: 34 },
    TraitRule { key: "Texture", value: "Black44", rarity_score: 15, liquidity_score: 5, visual_score: 45 },
    TraitRule { key: "Companion", value: "Crystal44", rarity_score: 52, liquidity_score: 24, visual_score: 56 },
    TraitRule { key: "Effect", value: "Ghost44", rarity_score: 89, liquidity_score: 43, visual_score: 67 },
    TraitRule { key: "Badge", value: "White44", rarity_score: 26, liquidity_score: 62, visual_score: 78 },
    TraitRule { key: "Mood", value: "Cyber44", rarity_score: 63, liquidity_score: 81, visual_score: 89 },
] }
pub fn trait_catalog_score(m: &NftMetadata) -> u32 {
    let mut index = BTreeMap::new();
    for a in &m.attributes { index.insert((a.trait_type.to_ascii_lowercase(), a.value.to_ascii_lowercase()), true); }
    let mut score = 0u32;
    for rule in trait_rule_catalog() { if index.contains_key(&(rule.key.to_ascii_lowercase(), rule.value.to_ascii_lowercase())) { score = score.saturating_add(rule.rarity_score + rule.liquidity_score + rule.visual_score); } }
    score.min(10_000)
}
pub fn evaluate_trait_rule_000(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue0"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_001(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple0"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_002(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar0"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_003(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red0"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_004(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange0"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_005(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar0"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_006(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green0"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_007(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal0"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_008(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel0"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_009(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold0"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_010(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void0"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_011(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro0"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_012(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver0"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_013(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon0"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_014(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal0"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_015(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black0"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_016(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal0"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_017(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost0"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_018(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white0"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_019(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber0"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_020(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue1"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_021(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple1"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_022(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar1"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_023(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red1"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_024(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange1"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_025(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar1"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_026(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green1"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_027(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal1"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_028(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel1"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_029(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold1"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_030(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void1"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_031(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro1"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_032(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver1"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_033(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon1"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_034(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal1"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_035(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black1"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_036(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal1"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_037(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost1"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_038(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white1"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_039(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber1"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_040(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue2"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_041(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple2"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_042(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar2"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_043(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red2"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_044(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange2"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_045(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar2"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_046(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green2"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_047(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal2"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_048(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel2"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_049(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold2"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_050(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void2"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_051(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro2"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_052(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver2"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_053(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon2"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_054(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal2"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_055(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black2"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_056(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal2"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_057(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost2"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_058(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white2"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_059(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber2"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_060(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue3"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_061(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple3"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_062(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar3"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_063(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red3"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_064(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange3"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_065(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar3"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_066(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green3"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_067(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal3"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_068(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel3"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_069(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold3"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_070(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void3"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_071(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro3"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_072(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver3"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_073(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon3"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_074(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal3"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_075(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black3"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_076(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal3"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_077(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost3"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_078(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white3"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_079(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber3"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_080(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue4"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_081(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple4"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_082(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar4"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_083(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red4"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_084(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange4"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_085(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar4"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_086(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green4"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_087(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal4"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_088(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel4"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_089(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold4"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_090(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void4"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_091(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro4"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_092(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver4"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_093(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon4"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_094(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal4"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_095(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black4"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_096(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal4"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_097(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost4"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_098(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white4"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_099(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber4"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_100(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue5"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_101(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple5"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_102(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar5"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_103(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red5"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_104(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange5"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_105(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar5"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_106(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green5"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_107(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal5"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_108(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel5"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_109(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold5"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_110(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void5"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_111(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro5"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_112(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver5"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_113(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon5"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_114(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal5"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_115(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black5"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_116(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal5"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_117(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost5"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_118(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white5"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_119(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber5"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_120(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue6"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_121(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple6"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_122(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar6"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_123(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red6"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_124(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange6"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_125(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar6"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_126(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green6"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_127(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal6"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_128(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel6"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_129(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold6"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_130(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void6"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_131(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro6"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_132(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver6"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_133(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon6"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_134(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal6"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_135(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black6"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_136(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal6"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_137(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost6"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_138(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white6"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_139(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber6"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_140(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue7"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_141(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple7"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_142(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar7"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_143(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red7"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_144(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange7"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_145(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar7"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_146(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green7"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_147(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal7"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_148(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel7"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_149(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold7"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_150(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void7"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_151(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro7"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_152(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver7"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_153(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon7"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_154(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal7"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_155(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black7"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_156(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal7"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_157(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost7"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_158(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white7"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_159(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber7"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_160(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue8"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_161(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple8"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_162(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar8"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_163(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red8"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_164(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange8"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_165(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar8"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_166(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green8"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_167(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal8"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_168(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel8"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_169(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold8"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_170(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void8"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_171(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro8"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_172(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver8"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_173(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon8"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_174(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal8"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_175(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black8"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_176(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal8"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_177(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost8"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_178(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white8"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_179(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber8"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_180(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue9"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_181(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple9"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_182(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar9"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_183(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red9"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_184(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange9"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_185(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar9"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_186(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green9"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_187(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal9"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_188(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel9"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_189(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold9"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_190(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void9"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_191(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro9"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_192(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver9"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_193(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon9"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_194(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal9"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_195(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black9"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_196(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal9"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_197(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost9"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_198(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white9"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_199(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber9"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_200(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue10"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_201(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple10"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_202(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar10"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_203(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red10"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_204(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange10"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_205(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar10"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_206(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green10"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_207(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal10"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_208(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel10"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_209(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold10"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_210(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void10"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_211(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro10"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_212(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver10"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_213(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon10"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_214(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal10"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_215(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black10"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_216(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal10"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_217(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost10"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_218(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white10"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_219(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber10"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_220(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue11"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_221(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple11"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_222(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar11"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_223(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red11"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_224(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange11"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_225(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar11"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_226(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green11"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_227(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal11"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_228(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel11"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_229(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold11"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_230(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void11"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_231(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro11"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_232(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver11"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_233(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon11"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_234(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal11"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_235(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black11"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_236(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal11"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_237(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost11"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_238(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white11"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_239(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber11"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_240(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue12"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_241(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple12"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_242(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar12"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_243(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red12"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_244(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange12"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_245(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar12"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_246(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green12"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_247(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal12"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_248(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel12"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_249(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold12"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_250(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void12"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_251(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro12"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_252(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver12"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_253(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon12"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_254(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal12"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_255(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black12"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_256(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal12"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_257(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost12"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_258(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white12"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_259(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber12"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_260(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue13"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_261(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple13"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_262(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar13"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_263(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red13"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_264(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange13"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_265(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar13"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_266(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green13"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_267(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal13"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_268(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel13"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_269(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold13"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_270(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void13"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_271(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro13"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_272(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver13"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_273(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon13"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_274(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal13"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_275(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black13"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_276(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal13"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_277(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost13"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_278(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white13"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_279(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber13"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_280(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue14"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_281(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple14"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_282(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar14"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_283(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red14"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_284(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange14"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_285(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar14"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_286(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green14"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_287(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal14"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_288(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel14"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_289(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold14"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_290(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void14"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_291(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro14"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_292(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver14"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_293(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon14"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_294(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal14"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_295(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black14"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_296(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal14"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_297(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost14"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_298(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white14"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_299(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber14"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_300(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue15"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_301(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple15"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_302(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar15"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_303(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red15"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_304(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange15"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_305(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar15"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_306(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green15"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_307(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal15"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_308(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel15"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_309(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold15"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_310(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void15"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_311(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro15"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_312(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver15"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_313(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon15"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_314(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal15"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_315(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black15"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_316(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal15"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_317(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost15"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_318(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white15"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_319(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber15"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_320(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue16"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_321(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple16"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_322(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar16"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_323(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red16"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_324(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange16"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_325(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar16"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_326(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green16"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_327(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal16"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_328(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel16"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_329(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold16"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_330(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void16"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_331(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro16"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_332(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver16"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_333(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon16"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_334(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal16"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_335(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black16"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_336(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal16"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_337(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost16"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_338(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white16"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_339(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber16"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_340(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue17"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_341(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple17"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_342(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar17"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_343(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red17"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_344(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange17"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_345(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar17"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_346(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green17"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_347(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal17"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_348(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel17"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_349(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold17"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_350(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void17"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_351(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro17"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_352(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver17"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_353(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon17"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_354(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal17"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_355(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black17"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_356(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal17"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_357(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost17"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_358(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white17"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_359(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber17"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_360(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue18"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_361(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple18"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_362(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar18"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_363(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red18"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_364(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange18"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_365(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar18"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_366(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green18"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_367(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal18"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_368(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel18"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_369(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold18"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_370(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void18"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_371(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro18"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_372(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver18"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_373(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon18"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_374(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal18"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_375(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black18"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_376(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal18"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_377(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost18"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_378(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white18"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_379(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber18"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_380(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue19"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_381(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple19"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_382(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar19"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_383(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red19"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_384(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange19"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_385(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar19"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_386(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green19"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_387(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal19"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_388(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel19"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_389(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold19"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_390(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void19"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_391(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro19"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_392(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver19"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_393(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon19"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_394(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal19"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_395(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black19"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_396(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal19"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_397(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost19"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_398(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white19"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_399(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber19"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_400(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue20"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_401(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple20"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_402(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar20"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_403(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red20"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_404(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange20"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_405(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar20"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_406(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green20"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_407(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal20"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_408(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel20"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_409(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold20"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_410(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void20"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_411(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro20"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_412(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver20"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_413(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon20"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_414(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal20"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_415(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black20"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_416(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal20"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_417(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost20"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_418(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white20"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_419(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber20"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_420(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue21"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_421(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple21"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_422(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar21"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_423(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red21"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_424(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange21"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_425(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar21"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_426(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green21"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_427(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal21"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_428(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel21"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_429(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold21"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_430(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void21"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_431(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro21"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_432(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver21"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_433(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon21"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_434(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal21"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_435(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black21"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_436(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal21"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_437(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost21"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_438(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white21"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_439(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber21"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_440(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue22"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_441(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple22"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_442(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar22"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_443(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red22"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_444(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange22"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_445(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar22"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_446(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green22"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_447(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal22"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_448(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel22"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_449(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold22"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_450(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void22"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_451(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro22"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_452(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver22"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_453(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon22"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_454(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal22"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_455(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black22"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_456(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal22"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_457(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost22"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_458(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white22"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_459(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber22"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_460(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue23"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_461(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple23"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_462(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar23"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_463(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red23"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_464(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange23"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_465(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar23"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_466(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green23"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_467(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal23"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_468(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel23"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_469(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold23"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_470(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void23"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_471(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro23"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_472(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver23"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_473(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon23"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_474(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal23"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_475(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black23"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_476(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal23"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_477(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost23"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_478(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white23"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_479(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber23"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_480(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue24"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_481(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple24"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_482(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar24"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_483(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red24"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_484(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange24"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_485(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar24"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_486(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green24"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_487(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal24"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_488(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel24"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_489(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold24"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_490(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void24"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_491(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro24"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_492(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver24"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_493(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon24"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_494(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal24"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_495(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black24"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_496(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal24"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_497(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost24"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_498(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white24"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_499(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber24"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_500(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue25"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_501(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple25"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_502(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar25"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_503(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red25"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_504(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange25"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_505(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar25"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_506(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green25"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_507(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal25"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_508(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel25"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_509(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold25"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_510(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void25"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_511(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro25"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_512(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver25"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_513(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon25"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_514(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal25"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_515(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black25"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_516(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal25"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_517(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost25"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_518(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white25"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_519(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber25"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_520(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue26"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_521(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple26"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_522(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar26"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_523(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red26"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_524(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange26"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_525(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar26"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_526(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green26"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_527(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal26"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_528(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel26"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_529(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold26"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_530(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void26"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_531(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro26"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_532(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver26"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_533(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon26"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_534(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal26"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_535(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black26"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_536(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal26"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_537(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost26"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_538(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white26"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_539(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber26"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_540(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue27"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_541(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple27"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_542(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar27"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_543(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red27"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_544(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange27"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_545(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar27"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_546(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green27"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_547(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal27"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_548(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel27"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_549(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold27"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_550(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void27"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_551(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro27"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_552(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver27"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_553(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon27"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_554(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal27"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_555(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black27"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_556(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal27"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_557(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost27"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_558(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white27"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_559(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber27"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_560(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue28"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_561(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple28"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_562(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar28"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_563(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red28"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_564(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange28"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_565(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar28"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_566(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green28"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_567(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal28"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_568(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel28"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_569(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold28"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_570(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void28"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_571(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro28"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_572(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver28"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_573(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon28"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_574(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal28"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_575(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black28"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_576(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal28"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_577(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost28"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_578(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white28"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_579(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber28"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_580(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue29"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_581(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple29"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_582(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar29"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_583(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red29"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_584(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange29"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_585(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar29"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_586(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green29"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_587(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal29"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_588(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel29"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_589(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold29"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_590(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void29"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_591(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro29"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_592(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver29"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_593(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon29"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_594(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal29"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_595(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black29"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_596(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal29"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_597(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost29"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_598(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white29"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_599(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber29"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_600(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue30"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_601(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple30"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_602(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar30"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_603(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red30"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_604(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange30"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_605(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar30"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_606(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green30"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_607(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal30"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_608(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel30"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_609(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold30"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_610(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void30"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_611(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro30"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_612(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver30"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_613(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon30"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_614(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal30"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_615(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black30"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_616(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal30"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_617(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost30"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_618(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white30"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_619(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber30"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_620(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue31"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_621(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple31"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_622(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar31"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_623(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red31"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_624(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange31"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_625(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar31"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_626(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green31"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_627(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal31"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_628(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel31"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_629(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold31"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_630(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void31"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_631(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro31"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_632(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver31"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_633(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon31"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_634(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal31"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_635(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black31"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_636(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal31"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_637(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost31"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_638(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white31"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_639(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber31"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_640(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue32"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_641(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple32"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_642(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar32"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_643(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red32"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_644(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange32"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_645(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar32"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_646(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green32"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_647(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal32"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_648(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel32"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_649(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold32"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_650(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void32"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_651(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro32"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_652(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver32"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_653(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon32"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_654(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal32"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_655(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black32"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_656(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal32"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_657(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost32"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_658(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white32"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_659(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber32"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_660(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue33"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_661(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple33"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_662(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar33"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_663(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red33"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_664(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange33"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_665(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar33"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_666(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green33"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_667(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal33"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_668(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel33"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_669(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold33"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_670(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void33"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_671(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro33"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_672(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver33"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_673(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon33"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_674(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal33"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_675(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black33"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_676(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal33"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_677(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost33"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_678(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white33"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_679(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber33"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_680(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue34"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_681(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple34"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_682(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar34"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_683(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red34"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_684(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange34"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_685(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar34"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_686(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green34"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_687(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal34"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_688(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel34"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_689(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold34"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_690(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void34"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_691(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro34"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_692(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver34"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_693(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon34"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_694(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal34"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_695(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black34"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_696(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal34"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_697(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost34"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_698(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white34"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_699(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber34"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_700(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue35"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_701(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple35"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_702(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar35"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_703(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red35"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_704(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange35"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_705(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar35"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_706(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green35"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_707(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal35"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_708(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel35"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_709(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold35"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_710(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void35"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_711(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro35"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_712(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver35"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_713(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon35"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_714(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal35"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_715(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black35"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_716(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal35"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_717(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost35"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_718(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white35"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_719(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber35"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_720(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue36"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_721(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple36"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_722(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar36"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_723(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red36"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_724(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange36"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_725(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar36"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_726(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green36"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_727(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal36"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_728(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel36"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_729(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold36"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_730(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void36"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_731(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro36"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_732(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver36"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_733(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon36"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_734(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal36"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_735(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black36"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_736(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal36"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_737(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost36"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_738(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white36"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_739(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber36"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_740(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue37"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_741(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple37"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_742(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar37"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_743(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red37"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_744(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange37"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_745(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar37"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_746(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green37"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_747(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal37"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_748(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel37"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_749(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold37"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_750(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void37"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_751(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro37"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_752(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver37"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_753(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon37"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_754(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal37"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_755(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black37"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_756(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal37"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_757(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost37"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_758(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white37"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_759(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber37"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_760(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue38"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_761(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple38"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_762(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar38"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_763(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red38"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_764(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange38"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_765(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar38"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_766(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green38"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_767(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal38"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_768(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel38"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_769(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold38"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_770(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void38"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_771(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro38"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_772(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver38"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_773(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon38"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_774(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal38"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_775(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black38"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_776(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal38"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_777(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost38"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_778(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white38"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_779(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber38"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_780(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue39"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_781(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple39"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_782(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar39"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_783(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red39"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_784(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange39"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_785(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar39"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_786(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green39"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_787(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal39"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_788(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel39"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_789(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold39"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_790(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void39"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_791(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro39"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_792(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver39"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_793(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon39"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_794(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal39"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_795(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black39"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_796(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal39"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_797(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost39"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_798(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white39"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_799(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber39"));
    if has { 63 + 81 + 89 } else { 0 }
}
pub fn evaluate_trait_rule_800(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue40"));
    if has { 0 + 0 + 0 } else { 0 }
}
pub fn evaluate_trait_rule_801(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple40"));
    if has { 37 + 19 + 11 } else { 0 }
}
pub fn evaluate_trait_rule_802(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar40"));
    if has { 74 + 38 + 22 } else { 0 }
}
pub fn evaluate_trait_rule_803(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red40"));
    if has { 11 + 57 + 33 } else { 0 }
}
pub fn evaluate_trait_rule_804(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange40"));
    if has { 48 + 76 + 44 } else { 0 }
}
pub fn evaluate_trait_rule_805(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar40"));
    if has { 85 + 95 + 55 } else { 0 }
}
pub fn evaluate_trait_rule_806(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green40"));
    if has { 22 + 14 + 66 } else { 0 }
}
pub fn evaluate_trait_rule_807(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal40"));
    if has { 59 + 33 + 77 } else { 0 }
}
pub fn evaluate_trait_rule_808(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel40"));
    if has { 96 + 52 + 88 } else { 0 }
}
pub fn evaluate_trait_rule_809(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold40"));
    if has { 33 + 71 + 99 } else { 0 }
}
pub fn evaluate_trait_rule_810(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void40"));
    if has { 70 + 90 + 10 } else { 0 }
}
pub fn evaluate_trait_rule_811(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro40"));
    if has { 7 + 9 + 21 } else { 0 }
}
pub fn evaluate_trait_rule_812(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver40"));
    if has { 44 + 28 + 32 } else { 0 }
}
pub fn evaluate_trait_rule_813(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon40"));
    if has { 81 + 47 + 43 } else { 0 }
}
pub fn evaluate_trait_rule_814(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal40"));
    if has { 18 + 66 + 54 } else { 0 }
}
pub fn evaluate_trait_rule_815(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black40"));
    if has { 55 + 85 + 65 } else { 0 }
}
pub fn evaluate_trait_rule_816(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal40"));
    if has { 92 + 4 + 76 } else { 0 }
}
pub fn evaluate_trait_rule_817(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost40"));
    if has { 29 + 23 + 87 } else { 0 }
}
pub fn evaluate_trait_rule_818(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white40"));
    if has { 66 + 42 + 98 } else { 0 }
}
pub fn evaluate_trait_rule_819(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber40"));
    if has { 3 + 61 + 9 } else { 0 }
}
pub fn evaluate_trait_rule_820(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue41"));
    if has { 40 + 80 + 20 } else { 0 }
}
pub fn evaluate_trait_rule_821(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple41"));
    if has { 77 + 99 + 31 } else { 0 }
}
pub fn evaluate_trait_rule_822(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar41"));
    if has { 14 + 18 + 42 } else { 0 }
}
pub fn evaluate_trait_rule_823(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red41"));
    if has { 51 + 37 + 53 } else { 0 }
}
pub fn evaluate_trait_rule_824(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange41"));
    if has { 88 + 56 + 64 } else { 0 }
}
pub fn evaluate_trait_rule_825(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar41"));
    if has { 25 + 75 + 75 } else { 0 }
}
pub fn evaluate_trait_rule_826(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green41"));
    if has { 62 + 94 + 86 } else { 0 }
}
pub fn evaluate_trait_rule_827(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal41"));
    if has { 99 + 13 + 97 } else { 0 }
}
pub fn evaluate_trait_rule_828(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel41"));
    if has { 36 + 32 + 8 } else { 0 }
}
pub fn evaluate_trait_rule_829(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold41"));
    if has { 73 + 51 + 19 } else { 0 }
}
pub fn evaluate_trait_rule_830(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void41"));
    if has { 10 + 70 + 30 } else { 0 }
}
pub fn evaluate_trait_rule_831(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro41"));
    if has { 47 + 89 + 41 } else { 0 }
}
pub fn evaluate_trait_rule_832(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver41"));
    if has { 84 + 8 + 52 } else { 0 }
}
pub fn evaluate_trait_rule_833(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon41"));
    if has { 21 + 27 + 63 } else { 0 }
}
pub fn evaluate_trait_rule_834(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal41"));
    if has { 58 + 46 + 74 } else { 0 }
}
pub fn evaluate_trait_rule_835(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black41"));
    if has { 95 + 65 + 85 } else { 0 }
}
pub fn evaluate_trait_rule_836(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal41"));
    if has { 32 + 84 + 96 } else { 0 }
}
pub fn evaluate_trait_rule_837(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost41"));
    if has { 69 + 3 + 7 } else { 0 }
}
pub fn evaluate_trait_rule_838(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white41"));
    if has { 6 + 22 + 18 } else { 0 }
}
pub fn evaluate_trait_rule_839(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber41"));
    if has { 43 + 41 + 29 } else { 0 }
}
pub fn evaluate_trait_rule_840(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue42"));
    if has { 80 + 60 + 40 } else { 0 }
}
pub fn evaluate_trait_rule_841(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple42"));
    if has { 17 + 79 + 51 } else { 0 }
}
pub fn evaluate_trait_rule_842(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar42"));
    if has { 54 + 98 + 62 } else { 0 }
}
pub fn evaluate_trait_rule_843(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red42"));
    if has { 91 + 17 + 73 } else { 0 }
}
pub fn evaluate_trait_rule_844(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange42"));
    if has { 28 + 36 + 84 } else { 0 }
}
pub fn evaluate_trait_rule_845(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar42"));
    if has { 65 + 55 + 95 } else { 0 }
}
pub fn evaluate_trait_rule_846(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green42"));
    if has { 2 + 74 + 6 } else { 0 }
}
pub fn evaluate_trait_rule_847(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal42"));
    if has { 39 + 93 + 17 } else { 0 }
}
pub fn evaluate_trait_rule_848(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel42"));
    if has { 76 + 12 + 28 } else { 0 }
}
pub fn evaluate_trait_rule_849(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold42"));
    if has { 13 + 31 + 39 } else { 0 }
}
pub fn evaluate_trait_rule_850(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void42"));
    if has { 50 + 50 + 50 } else { 0 }
}
pub fn evaluate_trait_rule_851(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro42"));
    if has { 87 + 69 + 61 } else { 0 }
}
pub fn evaluate_trait_rule_852(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver42"));
    if has { 24 + 88 + 72 } else { 0 }
}
pub fn evaluate_trait_rule_853(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon42"));
    if has { 61 + 7 + 83 } else { 0 }
}
pub fn evaluate_trait_rule_854(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal42"));
    if has { 98 + 26 + 94 } else { 0 }
}
pub fn evaluate_trait_rule_855(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black42"));
    if has { 35 + 45 + 5 } else { 0 }
}
pub fn evaluate_trait_rule_856(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal42"));
    if has { 72 + 64 + 16 } else { 0 }
}
pub fn evaluate_trait_rule_857(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost42"));
    if has { 9 + 83 + 27 } else { 0 }
}
pub fn evaluate_trait_rule_858(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white42"));
    if has { 46 + 2 + 38 } else { 0 }
}
pub fn evaluate_trait_rule_859(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber42"));
    if has { 83 + 21 + 49 } else { 0 }
}
pub fn evaluate_trait_rule_860(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue43"));
    if has { 20 + 40 + 60 } else { 0 }
}
pub fn evaluate_trait_rule_861(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple43"));
    if has { 57 + 59 + 71 } else { 0 }
}
pub fn evaluate_trait_rule_862(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar43"));
    if has { 94 + 78 + 82 } else { 0 }
}
pub fn evaluate_trait_rule_863(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red43"));
    if has { 31 + 97 + 93 } else { 0 }
}
pub fn evaluate_trait_rule_864(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange43"));
    if has { 68 + 16 + 4 } else { 0 }
}
pub fn evaluate_trait_rule_865(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar43"));
    if has { 5 + 35 + 15 } else { 0 }
}
pub fn evaluate_trait_rule_866(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green43"));
    if has { 42 + 54 + 26 } else { 0 }
}
pub fn evaluate_trait_rule_867(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal43"));
    if has { 79 + 73 + 37 } else { 0 }
}
pub fn evaluate_trait_rule_868(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel43"));
    if has { 16 + 92 + 48 } else { 0 }
}
pub fn evaluate_trait_rule_869(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold43"));
    if has { 53 + 11 + 59 } else { 0 }
}
pub fn evaluate_trait_rule_870(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void43"));
    if has { 90 + 30 + 70 } else { 0 }
}
pub fn evaluate_trait_rule_871(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro43"));
    if has { 27 + 49 + 81 } else { 0 }
}
pub fn evaluate_trait_rule_872(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver43"));
    if has { 64 + 68 + 92 } else { 0 }
}
pub fn evaluate_trait_rule_873(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon43"));
    if has { 1 + 87 + 3 } else { 0 }
}
pub fn evaluate_trait_rule_874(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal43"));
    if has { 38 + 6 + 14 } else { 0 }
}
pub fn evaluate_trait_rule_875(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black43"));
    if has { 75 + 25 + 25 } else { 0 }
}
pub fn evaluate_trait_rule_876(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal43"));
    if has { 12 + 44 + 36 } else { 0 }
}
pub fn evaluate_trait_rule_877(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost43"));
    if has { 49 + 63 + 47 } else { 0 }
}
pub fn evaluate_trait_rule_878(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white43"));
    if has { 86 + 82 + 58 } else { 0 }
}
pub fn evaluate_trait_rule_879(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber43"));
    if has { 23 + 1 + 69 } else { 0 }
}
pub fn evaluate_trait_rule_880(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("background") && a.value.eq_ignore_ascii_case("blue44"));
    if has { 60 + 20 + 80 } else { 0 }
}
pub fn evaluate_trait_rule_881(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("body") && a.value.eq_ignore_ascii_case("purple44"));
    if has { 97 + 39 + 91 } else { 0 }
}
pub fn evaluate_trait_rule_882(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("eyes") && a.value.eq_ignore_ascii_case("solar44"));
    if has { 34 + 58 + 2 } else { 0 }
}
pub fn evaluate_trait_rule_883(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mouth") && a.value.eq_ignore_ascii_case("red44"));
    if has { 71 + 77 + 13 } else { 0 }
}
pub fn evaluate_trait_rule_884(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("hat") && a.value.eq_ignore_ascii_case("orange44"));
    if has { 8 + 96 + 24 } else { 0 }
}
pub fn evaluate_trait_rule_885(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("clothes") && a.value.eq_ignore_ascii_case("lunar44"));
    if has { 45 + 15 + 35 } else { 0 }
}
pub fn evaluate_trait_rule_886(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("accessory") && a.value.eq_ignore_ascii_case("green44"));
    if has { 82 + 34 + 46 } else { 0 }
}
pub fn evaluate_trait_rule_887(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("weapon") && a.value.eq_ignore_ascii_case("teal44"));
    if has { 19 + 53 + 57 } else { 0 }
}
pub fn evaluate_trait_rule_888(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("aura") && a.value.eq_ignore_ascii_case("pixel44"));
    if has { 56 + 72 + 68 } else { 0 }
}
pub fn evaluate_trait_rule_889(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("frame") && a.value.eq_ignore_ascii_case("gold44"));
    if has { 93 + 91 + 79 } else { 0 }
}
pub fn evaluate_trait_rule_890(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("rarity") && a.value.eq_ignore_ascii_case("void44"));
    if has { 30 + 10 + 90 } else { 0 }
}
pub fn evaluate_trait_rule_891(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("edition") && a.value.eq_ignore_ascii_case("retro44"));
    if has { 67 + 29 + 1 } else { 0 }
}
pub fn evaluate_trait_rule_892(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("artist") && a.value.eq_ignore_ascii_case("silver44"));
    if has { 4 + 48 + 12 } else { 0 }
}
pub fn evaluate_trait_rule_893(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("season") && a.value.eq_ignore_ascii_case("neon44"));
    if has { 41 + 67 + 23 } else { 0 }
}
pub fn evaluate_trait_rule_894(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("chain") && a.value.eq_ignore_ascii_case("royal44"));
    if has { 78 + 86 + 34 } else { 0 }
}
pub fn evaluate_trait_rule_895(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("texture") && a.value.eq_ignore_ascii_case("black44"));
    if has { 15 + 5 + 45 } else { 0 }
}
pub fn evaluate_trait_rule_896(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("companion") && a.value.eq_ignore_ascii_case("crystal44"));
    if has { 52 + 24 + 56 } else { 0 }
}
pub fn evaluate_trait_rule_897(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("effect") && a.value.eq_ignore_ascii_case("ghost44"));
    if has { 89 + 43 + 67 } else { 0 }
}
pub fn evaluate_trait_rule_898(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("badge") && a.value.eq_ignore_ascii_case("white44"));
    if has { 26 + 62 + 78 } else { 0 }
}
pub fn evaluate_trait_rule_899(m: &NftMetadata) -> u32 {
    let has = m.attributes.iter().any(|a| a.trait_type.eq_ignore_ascii_case("mood") && a.value.eq_ignore_ascii_case("cyber44"));
    if has { 63 + 81 + 89 } else { 0 }
}