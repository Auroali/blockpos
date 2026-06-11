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
    pub fn pack(&self, format: constants::PackedFormat) -> i64 {
        format.pack(self.x, self.y, self.z)
    }

    pub fn unpack(packed: i64, format: constants::PackedFormat) -> Self {
        let x = format.get_x(packed);
        let y = format.get_y(packed);
        let z = format.get_z(packed);
        Self { x, y, z }
    }
}

impl Display for BlockPos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.x, self.y, self.z)
    }
}

fn main() {
    let mode = Mode::parse();
    match mode {
        Mode::Unpack(packed) => {
            println!(
                "{}",
                BlockPos::unpack(packed.value, constants::PackedFormat::Modern)
            )
        }
        Mode::Pack(pos) => {
            println!("{}", pos.pack(constants::PackedFormat::Modern))
        }
    }
}
