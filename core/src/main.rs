use luna_core::Engine;
use std::path::PathBuf;
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let path = PathBuf::from(args.get(1).expect("model path"));
    let user = args.get(2).cloned().unwrap_or_else(|| "你叫什么名字？".into());
    let engine = Engine::load(&path, 2048)?;
    println!("{}", engine.generate("你是 Luna-Ultra-1214，由 Stellae Vanae 制作的本地轻量模型。回答自然简洁。", &user, 96)?);
    Ok(())
}
