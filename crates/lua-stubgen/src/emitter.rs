use std::fmt::Write as FmtWrite;
use std::path::Path;

use crate::doc_walker::{DocModule, DocParam, DocSymbol, SymbolKind};

pub fn emit(output_dir: &Path, modules: &[DocModule]) -> anyhow::Result<()> {
    let lib_dir = output_dir.join("library");
    std::fs::create_dir_all(&lib_dir)?;

    // Remove stale .lua files that are no longer generated (e.g. a module whose
    // docs now produce no symbols).  Build the expected filenames first, then
    // delete anything in library/ that isn't in that set.
    let expected_files: std::collections::HashSet<String> = modules
        .iter()
        .map(|m| format!("{}.lua", m.lua_path))
        .collect();
    if let Ok(read_dir) = std::fs::read_dir(&lib_dir) {
        for entry in read_dir.filter_map(|e| e.ok()) {
            let fname = entry.file_name().to_string_lossy().to_string();
            if fname.ends_with(".lua") && !expected_files.contains(&fname) {
                let _ = std::fs::remove_file(entry.path());
                eprintln!("  removed stale {}", entry.path().display());
            }
        }
    }

    for module in modules {
        let filename = if module.class_name.is_some() {
            format!("{}.lua", module.lua_path)
        } else {
            // "kumo.dkim" → "kumo.dkim.lua"
            format!("{}.lua", module.lua_path)
        };

        let path = lib_dir.join(&filename);
        let content = if module.class_name.is_some() {
            emit_class(module)
        } else {
            emit_module(module, modules)
        };
        std::fs::write(&path, content)?;
        eprintln!("  wrote {}", path.display());
    }

    emit_config(output_dir)?;
    Ok(())
}

fn emit_module(module: &DocModule, all_modules: &[DocModule]) -> String {
    let mut out = String::new();
    writeln!(out, "---@meta").unwrap();
    writeln!(out).unwrap();

    let class_name = module_class_name(&module.lua_path);
    writeln!(out, "---@class {class_name}").unwrap();

    // Emit direct submodule fields (e.g. kumo → ---@field dkim kumomta.dkim)
    let prefix = format!("{}.", module.lua_path);
    let mut submodule_fields: Vec<(&str, String)> = all_modules
        .iter()
        .filter(|m| m.class_name.is_none())
        .filter_map(|m| {
            m.lua_path.strip_prefix(&prefix).and_then(|rest| {
                if rest.contains('.') { None } else { Some((rest, module_class_name(&m.lua_path))) }
            })
        })
        .collect();
    submodule_fields.sort_by_key(|(k, _)| *k);
    for (sub, sub_class) in &submodule_fields {
        writeln!(out, "---@field {sub} {sub_class}").unwrap();
    }

    writeln!(out, "local M = {{}}").unwrap();

    for sym in &module.symbols {
        writeln!(out).unwrap();
        emit_symbol_doc(&mut out, sym, module);
        match sym.kind {
            SymbolKind::Function => {
                let params_str = param_names_str(&sym.params);
                writeln!(out, "function M.{}({}) end", sym.name, params_str).unwrap();
            }
            SymbolKind::TableConstructor => {
                let params_class = table_params_class_name(&module.lua_path, &sym.name);
                // Emit the params class definition before the function
                emit_table_params_class(&mut out, &params_class, &sym.table_fields);
                writeln!(out).unwrap();
                emit_symbol_annotations(&mut out, sym, Some(&params_class));
                writeln!(out, "function M.{}(PARAMS) end", sym.name).unwrap();
            }
            SymbolKind::Field => {
                // Module-level field (rare)
                if let Some(ref rt) = sym.return_type {
                    writeln!(out, "---@type {rt}").unwrap();
                }
                writeln!(out, "M.{} = nil", sym.name).unwrap();
            }
            SymbolKind::Method => {
                // Method on a module (unusual but handle gracefully)
                let params_str = param_names_str(&sym.params);
                writeln!(out, "function M:{}({}) end", sym.name, params_str).unwrap();
            }
        }
    }

    writeln!(out).unwrap();
    writeln!(out, "return M").unwrap();
    out
}

fn emit_class(module: &DocModule) -> String {
    let class_name = module.class_name.as_deref().unwrap();
    // Use just the last segment as the local variable name ("KumoMTA.Message" → "Message")
    let local_name = class_name.rsplit('.').next().unwrap_or(class_name);
    let mut out = String::new();
    writeln!(out, "---@meta").unwrap();
    writeln!(out).unwrap();

    // Collect fields vs methods
    let fields: Vec<_> = module
        .symbols
        .iter()
        .filter(|s| s.kind == SymbolKind::Field)
        .collect();
    let methods: Vec<_> = module
        .symbols
        .iter()
        .filter(|s| s.kind != SymbolKind::Field)
        .collect();

    // Emit class definition with fields inline
    writeln!(out, "---@class {class_name}").unwrap();
    for field in &fields {
        let lua_type = field
            .return_type
            .as_deref()
            .unwrap_or(if field.params.is_empty() { "string" } else { "any" });
        if field.description.is_empty() {
            writeln!(out, "---@field {} {}", field.name, lua_type).unwrap();
        } else {
            writeln!(
                out,
                "---@field {} {} {}",
                field.name, lua_type, field.description
            )
            .unwrap();
        }
    }
    writeln!(out, "local {local_name} = {{}}").unwrap();

    // Emit methods
    for sym in &methods {
        writeln!(out).unwrap();
        match sym.kind {
            SymbolKind::TableConstructor => {
                let params_class = table_params_class_name(class_name, &sym.name);
                emit_table_params_class(&mut out, &params_class, &sym.table_fields);
                writeln!(out).unwrap();
                emit_symbol_annotations(&mut out, sym, Some(&params_class));
                writeln!(out, "function {local_name}:{}(PARAMS) end", sym.name).unwrap();
            }
            SymbolKind::Method => {
                emit_symbol_doc(&mut out, sym, &DocModule {
                    lua_path: module.lua_path.clone(),
                    class_name: module.class_name.clone(),
                    symbols: vec![],
                });
                let params_str = param_names_str(&sym.params);
                writeln!(
                    out,
                    "function {local_name}:{}({}) end",
                    sym.name, params_str
                )
                .unwrap();
            }
            SymbolKind::Function => {
                emit_symbol_doc(&mut out, sym, &DocModule {
                    lua_path: module.lua_path.clone(),
                    class_name: module.class_name.clone(),
                    symbols: vec![],
                });
                let params_str = param_names_str(&sym.params);
                writeln!(
                    out,
                    "function {local_name}.{}({}) end",
                    sym.name, params_str
                )
                .unwrap();
            }
            SymbolKind::Field => unreachable!("filtered above"),
        }
    }

    out
}

fn emit_symbol_doc(out: &mut String, sym: &DocSymbol, _module: &DocModule) {
    if !sym.description.is_empty() {
        let desc = sanitize_comment(&sym.description);
        writeln!(out, "---{desc}").unwrap();
    }
    emit_symbol_annotations(out, sym, None);
}

fn emit_symbol_annotations(out: &mut String, sym: &DocSymbol, params_class: Option<&str>) {
    if let Some(pc) = params_class {
        writeln!(out, "---@param PARAMS {pc}").unwrap();
    } else {
        for param in &sym.params {
            let optional_mark = if param.optional { "?" } else { "" };
            let lua_type = format!("{}{}", param.lua_type, optional_mark);
            if param.description.is_empty() {
                writeln!(out, "---@param {} {}", param.name, lua_type).unwrap();
            } else {
                let desc = sanitize_comment(&param.description);
                writeln!(out, "---@param {} {} {}", param.name, lua_type, desc).unwrap();
            }
        }
    }
    if let Some(ref rt) = sym.return_type {
        writeln!(out, "---@return {rt}").unwrap();
    }
}

fn emit_table_params_class(out: &mut String, class_name: &str, fields: &[DocParam]) {
    writeln!(out, "---@class {class_name}").unwrap();
    for field in fields {
        let optional_mark = if field.optional { "?" } else { "" };
        let lua_type = format!("{}{}", field.lua_type, optional_mark);
        if field.description.is_empty() {
            writeln!(out, "---@field {} {}", field.name, lua_type).unwrap();
        } else {
            let desc = sanitize_comment(&field.description);
            writeln!(out, "---@field {} {} {}", field.name, lua_type, desc).unwrap();
        }
    }
}

fn param_names_str(params: &[DocParam]) -> String {
    params
        .iter()
        .map(|p| p.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn module_class_name(lua_path: &str) -> String {
    if lua_path == "kumo" {
        "kumomta".into()
    } else if let Some(rest) = lua_path.strip_prefix("kumo.") {
        format!("kumomta.{rest}")
    } else {
        lua_path.into()
    }
}

fn table_params_class_name(_module_or_class: &str, func_name: &str) -> String {
    // "kumo.dkim" + "rsa_sha256_signer" → "KumoMTA.RsaSha256SignerParams"
    // Strip "KumoMTA." prefix if present for class names
    let pascal = to_pascal_case(func_name);
    format!("kumomta.{pascal}Params")
}

fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}

fn sanitize_comment(s: &str) -> String {
    // Remove markdown link syntax, keep text; remove backticks; limit length
    let s = s.replace("```", "");
    // Resolve [text](url) → text
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            let mut link_text = String::new();
            let mut in_bracket = true;
            for inner in chars.by_ref() {
                if inner == ']' {
                    in_bracket = false;
                    break;
                }
                link_text.push(inner);
            }
            if !in_bracket {
                // consume (url)
                if chars.peek() == Some(&'(') {
                    for inner in chars.by_ref() {
                        if inner == ')' {
                            break;
                        }
                    }
                }
            }
            result.push_str(&link_text);
        } else {
            result.push(c);
        }
    }
    // Trim and cap at 120 chars
    let result = result.trim().to_string();
    if result.len() > 120 {
        format!("{}...", &result[..117])
    } else {
        result
    }
}

fn emit_config(output_dir: &Path) -> anyhow::Result<()> {
    let config = serde_json::json!({
        "name": "kumomta",
        "words": ["kumomta"],
        "settings": {
            "Lua.workspace.library": {
                "action": "add",
                "default": []
            }
        }
    });
    let config_path = output_dir.join("config.json");
    std::fs::write(&config_path, serde_json::to_string_pretty(&config)?)?;
    eprintln!("  wrote {}", config_path.display());
    Ok(())
}
