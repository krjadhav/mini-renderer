//! One-shot converter: `cargo run --example tga2png -- in.tga out.png`
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let input = args.next().expect("input path");
    let output = args.next().expect("output path");
    let img = image::open(&input)?;
    img.save(&output)?;
    println!("{input} -> {output}");
    Ok(())
}
