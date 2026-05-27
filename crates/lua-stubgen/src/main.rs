mod doc_walker;
mod emitter;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let docs_dir = std::path::Path::new(
        args.get(1).map(|s| s.as_str()).unwrap_or("docs/reference"),
    );
    let output_dir = std::path::Path::new(
        args.get(2)
            .map(|s| s.as_str())
            .unwrap_or("lua-types-addon"),
    );

    eprintln!("Reading docs from {}", docs_dir.display());
    let modules = doc_walker::walk(docs_dir)?;
    eprintln!("Found {} modules/classes", modules.len());
    for m in &modules {
        let kind = if m.class_name.is_some() {
            "class"
        } else {
            "module"
        };
        eprintln!("  [{kind}] {} ({} symbols)", m.lua_path, m.symbols.len());
    }

    eprintln!("Writing stubs to {}", output_dir.display());
    emitter::emit(output_dir, &modules)?;

    eprintln!("Done.");
    Ok(())
}
