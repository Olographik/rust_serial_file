use serialized_struct_derive::{DecodeRaw, EncodeRaw, SerializedStruct};

#[derive(SerializedStruct)]
enum Mode {
    Slow,
    Fast,
}

#[derive(EncodeRaw)]
enum Level {
    Low,
}

#[derive(DecodeRaw)]
union Number {
    integer: u32,
    float: f32,
}

fn main() {}
