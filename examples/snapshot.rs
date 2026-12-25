use loader::{
    products::{Frame, Products, HEIGHT, WIDTH},
    timeline::glitch_at,
};
use std::{env, fs};

fn main() -> std::io::Result<()> {
    let mut args = env::args().skip(1);
    let path = args.next().expect("usage: snapshot <file.ppm> [hover]");
    let hover = if args.next().as_deref() == Some("hover") {
        1.0
    } else {
        0.0
    };
    let frame = Frame {
        glitch: glitch_at(0.0),
        exit_hover: hover,
        load_hover: hover,
        changelog: 1.0,
        scroll: 0.0,
    };
    let mut bgra = vec![0u8; WIDTH * HEIGHT * 4];
    Products::default().render(&frame, None, &mut bgra);
    let mut ppm = format!("P6 {WIDTH} {HEIGHT} 255\n").into_bytes();
    ppm.extend(bgra.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]));
    fs::write(path, ppm)
}
