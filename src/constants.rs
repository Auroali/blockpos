static MULTIPLY_DE_BRUIJN_BIT_POSITION: [i64; 32] = [
    0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16, 7, 26,
    12, 18, 6, 11, 5, 10, 9,
];

const fn is_power_of_two(i: i64) -> bool {
    i != 0 && (i & (i - 1)) == 0
}

const fn smallest_power_of_two(val: i64) -> i64 {
    let mut i = val - 1;
    i |= i >> 1;
    i |= i >> 2;
    i |= i >> 4;
    i |= i >> 8;
    i |= i >> 16;
    i + 1
}

const fn calc_size_x(size: i64) -> i64 {
    let i = smallest_power_of_two(size);

    let value = if is_power_of_two(i) {
        i
    } else {
        smallest_power_of_two(i)
    };

    MULTIPLY_DE_BRUIJN_BIT_POSITION[((value.wrapping_mul(125613361) >> 27) & 31) as usize]
}

pub static SIZE_BITS_X: i64 = 1 + calc_size_x(30000000);
pub static SIZE_BITS_Z: i64 = SIZE_BITS_X;
pub static SIZE_BITS_Y: i64 = 64 - SIZE_BITS_X - SIZE_BITS_Z;

pub static BITS_X: i64 = (1 << SIZE_BITS_X) - 1;
pub static BITS_Y: i64 = (1 << SIZE_BITS_Y) - 1;
pub static BITS_Z: i64 = (1 << SIZE_BITS_Z) - 1;

pub static BIT_SHIFT_Z: u32 = SIZE_BITS_Y as u32;
pub static BIT_SHIFT_X: u32 = (SIZE_BITS_Y + SIZE_BITS_Z) as u32;
