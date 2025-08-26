use clap::Parser;
use std::fmt::Display;

mod constants;

#[derive(clap::Parser)]
enum Mode {
    Unpack(PackedValue),

    Pack(BlockPos),
}

#[derive(clap::Parser)]
#[command(allow_hyphen_values = true)]
struct BlockPos {
    x: i32,
    y: i32,
    z: i32,
}

#[derive(clap::Parser)]
#[command(allow_hyphen_values = true)]
struct PackedValue {
    value: i64,
}

impl BlockPos {
    pub fn pack(&self) -> i64 {
        let mut packed = 0;
        packed |= (self.x as i64 & constants::BITS_X).wrapping_shl(constants::BIT_SHIFT_X);
        packed |= self.y as i64 & constants::BITS_Y;
        packed |= (self.z as i64 & constants::BITS_Z).wrapping_shl(constants::BIT_SHIFT_Z);
        packed
    }
}

impl Display for BlockPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.x, self.y, self.z)
    }
}

impl From<i64> for BlockPos {
    fn from(value: i64) -> Self {
        let x = (value << (64 - (constants::BIT_SHIFT_X as i64) - constants::SIZE_BITS_X)
            >> (64 - constants::SIZE_BITS_X)) as i32;
        let y = (value << (64 - constants::SIZE_BITS_Y) >> (64 - constants::SIZE_BITS_Y)) as i32;
        let z = (value << (64 - (constants::BIT_SHIFT_Z as i64) - constants::SIZE_BITS_Z)
            >> (64 - constants::SIZE_BITS_Z)) as i32;

        Self { x, y, z }
    }
}

fn main() {
    let mode = Mode::parse();
    match mode {
        Mode::Unpack(packed) => {
            println!("{}", BlockPos::from(packed.value))
        }
        Mode::Pack(pos) => {
            println!("{}", pos.pack())
        }
    }
}
