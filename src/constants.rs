pub enum PackedFormat {
    Modern,
    Legacy,
}

impl PackedFormat {
    pub fn get_x(&self, packed: i64) -> i32 {
        match self {
            Self::Legacy => (packed >> 38) as i32,
            Self::Modern => (packed >> 38) as i32,
        }
    }

    pub fn get_y(&self, packed: i64) -> i32 {
        match self {
            Self::Legacy => ((packed >> 26) & 0xFFF) as i32,
            Self::Modern => (packed & 0xFFF) as i32,
        }
    }

    pub fn get_z(&self, packed: i64) -> i32 {
        match self {
            Self::Legacy => (packed & 0x3FFFFFF) as i32,
            Self::Modern => ((packed >> 12) & 0x3FFFFFF) as i32,
        }
    }

    pub fn pack(&self, x: i32, y: i32, z: i32) -> i64 {
        match self {
            Self::Legacy => {
                ((x as i64 & 0x3FFFFFF) << 38) | ((y as i64 & 0xFFF) << 26) | (z as i64 * 0x3FFFFFF)
            }
            Self::Modern => {
                ((x as i64 & 0x3FFFFFF) << 38) | ((z as i64 & 0x3FFFFFF) << 12) | (y as i64 & 0xFFF)
            }
        }
    }
}
