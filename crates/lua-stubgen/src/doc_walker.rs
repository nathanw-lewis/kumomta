use std::path::Path;

#[derive(Debug)]
pub struct DocModule {
    pub lua_path: String,
    pub class_name: Option<String>,
    pub symbols: Vec<DocSymbol>,
}

#[derive(Debug)]
pub struct DocSymbol {
    pub name: String,
    pub kind: SymbolKind,
    pub params: Vec<DocParam>,
    pub return_type: Option<String>,
    pub description: String,
    pub table_fields: Vec<DocParam>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum SymbolKind {
    Function,
    Method,
    Field,
    TableConstructor,
}

#[derive(Debug, Clone)]
pub struct DocParam {
    pub name: String,
    pub lua_type: String,
    pub optional: bool,
    pub description: String,
}

const SKIP_DIRS: &[&str] = &[
    "events",
    "http",
    "metrics",
    "kcli",
    "proxy",
    "tsa",
    "template",
    "kumo.api.inject",
    "policy-extras.mail_auth",
];

fn class_name_for_dir(dir: &str) -> Option<&'static str> {
    match dir {
        "address" => Some("kumomta.Address"),
        "addressheader" => Some("kumomta.AddressHeader"),
        "header" => Some("kumomta.Header"),
        "headermap" => Some("kumomta.HeaderMap"),
        "message" => Some("kumomta.Message"),
        "mimepart" => Some("kumomta.MimePart"),
        _ => None,
    }
}

pub fn walk(docs_dir: &Path) -> anyhow::Result<Vec<DocModule>> {
    let mut modules: Vec<DocModule> = Vec::new();

    let mut entries: Vec<_> = std::fs::read_dir(docs_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let dir_name = entry.file_name().to_string_lossy().to_string();

        if SKIP_DIRS.contains(&dir_name.as_str()) {
            continue;
        }

        let dir_path = entry.path();
        let class_name = class_name_for_dir(&dir_name).map(|s| s.to_string());

        let mut md_entries: Vec<_> = std::fs::read_dir(&dir_path)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                e.file_type().map(|t| t.is_file()).unwrap_or(false)
                    && name.ends_with(".md")
                    && name != "_index.md"
                    && name != "index.md"
            })
            .collect();
        md_entries.sort_by_key(|e| e.file_name());

        let mut symbols = Vec::new();

        for md_entry in &md_entries {
            let content = match std::fs::read_to_string(md_entry.path()) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("  skip {}: {e}", md_entry.path().display());
                    continue;
                }
            };

            let fname = md_entry.file_name();
            let fname_str = fname.to_string_lossy();
            let expected_name = fname_str.strip_suffix(".md").unwrap_or(&fname_str);

            match parse_symbol(&content, &class_name, expected_name) {
                Ok(Some(sym)) => symbols.push(sym),
                Ok(None) => {
                    eprintln!("  no symbol in {}", md_entry.path().display());
                }
                Err(e) => {
                    eprintln!("  error in {}: {e}", md_entry.path().display());
                }
            }
        }

        if symbols.is_empty() {
            continue;
        }

        // Determine the lua_path for this directory
        let lua_path = if class_name.is_some() {
            dir_name.clone()
        } else {
            // Infer from the first symbol's qualified name
            // The first symbol name is like "kumo.dkim.rsa_sha256_signer"
            // → module = "kumo.dkim"
            symbols
                .first()
                .and_then(|s| s.name.rfind('.').map(|p| s.name[..p].to_string()))
                .unwrap_or_else(|| dir_name.clone())
        };

        modules.push(DocModule {
            lua_path,
            class_name,
            symbols,
        });
    }

    modules.sort_by(|a, b| a.lua_path.cmp(&b.lua_path));
    Ok(modules)
}

fn parse_symbol(
    content: &str,
    _class_name: &Option<String>,
    expected_name: &str,
) -> anyhow::Result<Option<DocSymbol>> {
    let sig = match extract_first_code_block(content) {
        Some(s) => s.trim().to_string(),
        None => return Ok(None),
    };

    let description = extract_description(content);
    let h2_sections = extract_h2_sections(content);

    let parsed = match parse_sig(&sig, expected_name) {
        Some(p) => p,
        None => {
            eprintln!("  could not parse sig: {sig:?}");
            return Ok(None);
        }
    };

    // Reject if the parsed symbol doesn't match the expected file stem.
    // This catches class-doc pages (Time.md, Request.md, Response.md) nested
    // inside module dirs — their code blocks document another symbol entirely.
    if !parsed.symbol_name.eq_ignore_ascii_case(expected_name) {
        return Ok(None);
    }

    // Build params
    let params = if parsed.kind == SymbolKind::TableConstructor {
        // Params come from H2 sections
        Vec::new()
    } else {
        parsed
            .param_names
            .iter()
            .map(|(name, is_optional)| {
                // Try to find a matching H2 section for type info
                let h2_content = h2_sections
                    .iter()
                    .find(|(h, _)| h.eq_ignore_ascii_case(name))
                    .map(|(_, c)| c.as_str())
                    .unwrap_or("");
                let (lua_type, inferred_optional) = infer_type(h2_content, content, name);
                DocParam {
                    name: name.clone(),
                    lua_type,
                    optional: *is_optional || inferred_optional,
                    description: first_sentence(h2_content),
                }
            })
            .collect()
    };

    // Build table fields from H2 sections for table constructor, falling back
    // to bullet-list parsing when the doc uses "* `name` - desc" style instead.
    let table_fields = if parsed.kind == SymbolKind::TableConstructor {
        let from_h2: Vec<DocParam> = h2_sections
            .iter()
            .map(|(h2_name, h2_content)| {
                let (lua_type, optional) = infer_type(h2_content, content, h2_name);
                DocParam {
                    name: h2_name.clone(),
                    lua_type,
                    optional,
                    description: first_sentence(h2_content),
                }
            })
            .collect();
        if from_h2.is_empty() {
            extract_bullet_fields(content)
        } else {
            from_h2
        }
    } else {
        Vec::new()
    };

    let return_type = parsed
        .return_type
        .or_else(|| infer_return_type(content));

    Ok(Some(DocSymbol {
        name: parsed.symbol_name,
        kind: parsed.kind,
        params,
        return_type,
        description,
        table_fields,
    }))
}

struct ParsedSig {
    symbol_name: String,
    kind: SymbolKind,
    param_names: Vec<(String, bool)>,
    return_type: Option<String>,
}

fn parse_sig(sig: &str, expected_name: &str) -> Option<ParsedSig> {
    let sig = sig.trim();
    // Multi-line block: scan each line and return the first whose parsed symbol
    // matches the expected file-stem name.  This handles two bad patterns:
    //   1. Class-doc pages (Time.md) whose short block is a usage example.
    //   2. Function docs wrapped in kumo.on('event', function() ... end).
    if sig.contains('\n') {
        return sig
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("--"))
            .find_map(|line| {
                let parsed = parse_sig_line(line)?;
                if parsed.symbol_name.eq_ignore_ascii_case(expected_name) {
                    Some(parsed)
                } else {
                    None
                }
            });
    }
    parse_sig_line(sig)
}

fn parse_sig_line(sig: &str) -> Option<ParsedSig> {
    let sig = sig.trim();

    // Handle local field access: "local x = obj.field" (no parens or braces)
    if sig.starts_with("local ") {
        if let Some(rest) = sig.strip_prefix("local ").map(|s| s.trim()) {
            if let Some((_, rhs)) = rest.split_once(" = ") {
                let rhs = rhs.trim();
                if !rhs.contains('(') && !rhs.contains('{') {
                    if let Some(dot) = rhs.rfind('.') {
                        let field = rhs[dot + 1..].to_string();
                        return Some(ParsedSig {
                            symbol_name: field,
                            kind: SymbolKind::Field,
                            param_names: vec![],
                            return_type: None,
                        });
                    }
                }
            }
        }
    }

    // Strip result assignment: "MSG = kumo.make_message(...)"
    let (result_hint, sig) = strip_assignment(sig);

    // Method call: "message:set_recipient(ENVELOPE)" or "message:set_scheduling { SCHED }"
    if let Some(colon) = find_method_colon(sig) {
        let rest = &sig[colon + 1..];
        let paren_pos = rest.find('(');
        let brace_pos = rest.find('{');
        match (paren_pos, brace_pos) {
            (Some(p), Some(b)) if b < p => {
                // Table-arg method: obj:method { PARAMS }
                let method_name = rest[..b].trim().to_string();
                return Some(ParsedSig {
                    symbol_name: method_name,
                    kind: SymbolKind::TableConstructor,
                    param_names: vec![],
                    return_type: result_hint.and_then(hint_to_type),
                });
            }
            (Some(p), _) => {
                let method_name = rest[..p].trim().to_string();
                let args_str = &rest[p + 1..];
                let params = parse_param_list(args_str);
                return Some(ParsedSig {
                    symbol_name: method_name,
                    kind: SymbolKind::Method,
                    param_names: params,
                    return_type: result_hint.and_then(hint_to_type),
                });
            }
            (None, Some(b)) => {
                // Table-arg method with no parens variant
                let method_name = rest[..b].trim().to_string();
                return Some(ParsedSig {
                    symbol_name: method_name,
                    kind: SymbolKind::TableConstructor,
                    param_names: vec![],
                    return_type: result_hint.and_then(hint_to_type),
                });
            }
            (None, None) => {}
        }
    }

    // Table constructor: "module.func { PARAMS }" or ends with space + {
    // Also handle bare-string call: "module.func 'ARG'"
    let end = sig
        .find(|c: char| c == '(' || c == '{' || c == '\'' || c == '"')
        .unwrap_or(sig.len());
    let qualified = sig[..end].trim();
    let after = sig[end..].trim_start();

    if let Some(dot) = qualified.rfind('.') {
        let func_name = qualified[dot + 1..].trim().to_string();
        let (kind, params) = if after.starts_with('{') {
            (SymbolKind::TableConstructor, Vec::new())
        } else if after.starts_with('(') {
            (SymbolKind::Function, parse_param_list(&after[1..]))
        } else if after.starts_with('\'') || after.starts_with('"') {
            let arg = extract_quoted(after).unwrap_or_default();
            let param_name = if is_placeholder_ident(&arg) {
                arg
            } else {
                "INPUT".to_string()
            };
            (SymbolKind::Function, vec![(param_name, false)])
        } else {
            (SymbolKind::Function, Vec::new())
        };
        return Some(ParsedSig {
            symbol_name: func_name,
            kind,
            param_names: params,
            return_type: result_hint.and_then(hint_to_type),
        });
    }

    // Unqualified name (e.g., "sqlite.open" where the module prefix was the full name)
    // or a bare function call
    if let Some(paren) = sig.find('(') {
        let name = sig[..paren].trim().to_string();
        let params = parse_param_list(&sig[paren + 1..]);
        return Some(ParsedSig {
            symbol_name: name,
            kind: SymbolKind::Function,
            param_names: params,
            return_type: result_hint.and_then(hint_to_type),
        });
    }

    None
}

fn strip_assignment(sig: &str) -> (Option<String>, &str) {
    // Look for "VARNAME = rest" where VARNAME has no spaces or dots
    if let Some(eq) = sig.find(" = ") {
        let lhs = sig[..eq].trim();
        if lhs
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == ' ')
            && !lhs.contains('(')
        {
            let hint = lhs
                .split_whitespace()
                .last()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            return (hint, sig[eq + 3..].trim());
        }
    }
    (None, sig)
}

fn find_method_colon(sig: &str) -> Option<usize> {
    for (i, b) in sig.bytes().enumerate() {
        if b == b'(' || b == b'{' || b == b'\'' || b == b'"' {
            break;
        }
        if b == b':' && i > 0 {
            let left = sig[..i].trim();
            if left
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_')
                && !left.is_empty()
            {
                return Some(i);
            }
        }
    }
    None
}

fn extract_quoted(s: &str) -> Option<String> {
    let quote = s.chars().next()?;
    if quote != '\'' && quote != '"' {
        return None;
    }
    let inner = &s[quote.len_utf8()..];
    let end = inner.find(quote)?;
    Some(inner[..end].to_string())
}

fn is_placeholder_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
}

fn is_lua_reserved(s: &str) -> bool {
    matches!(
        s,
        "and" | "break"
            | "do"
            | "else"
            | "elseif"
            | "end"
            | "false"
            | "for"
            | "function"
            | "goto"
            | "if"
            | "in"
            | "local"
            | "nil"
            | "not"
            | "or"
            | "repeat"
            | "return"
            | "then"
            | "true"
            | "until"
            | "while"
    )
}

fn parse_param_list(args_str: &str) -> Vec<(String, bool)> {
    let args_str = args_str.trim().trim_end_matches(')').trim();
    if args_str.is_empty() {
        return Vec::new();
    }

    // Walk character by character, tracking bracket depth for the `func(a [, b [, c]])` convention.
    // Each `[` opens an optional section; params accumulated while depth > 0 are optional.
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut current = String::new();
    let mut depth: i32 = 0;
    let mut token_optional = false;

    for c in args_str.chars() {
        match c {
            '[' => {
                depth += 1;
                // If this `[` appears before any identifier has been accumulated for
                // the current token (style: `a, [b=default]`), mark the token optional.
                // When the `[` trails the previous identifier (style: `a [, b]`), the
                // comma handler will set token_optional from depth instead.
                let has_content = current.chars().any(|c| c != '[' && c != ']' && !c.is_whitespace());
                if !has_content {
                    token_optional = true;
                }
            }
            ']' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            ',' => {
                flush_param(&mut current, token_optional, &mut out);
                // depth reflects brackets seen so far; if we're still inside one,
                // the next token is optional
                token_optional = depth > 0;
            }
            _ => current.push(c),
        }
    }
    flush_param(&mut current, token_optional, &mut out);
    out
}

fn flush_param(buf: &mut String, optional: bool, out: &mut Vec<(String, bool)>) {
    let raw: String = buf
        .chars()
        .filter(|c| *c != '[' && *c != ']' && *c != '{' && *c != '}')
        .collect();
    let name = raw
        .trim()
        .split('=')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    buf.clear();
    if name.is_empty() || name.starts_with("--") || name == "..." {
        return;
    }
    let name = if is_lua_reserved(&name) {
        "value".to_string()
    } else {
        name
    };
    out.push((name, optional));
}

fn hint_to_type(hint: String) -> Option<String> {
    match hint.as_str() {
        "MSG" => Some("kumomta.Message".to_string()),
        "ADDRESS" | "SENDER" | "RECIPIENT" | "ENVELOPE" => {
            Some("kumomta.Address|string".to_string())
        }
        "MIMEPART" | "PART" | "MIME" => Some("kumomta.MimePart".to_string()),
        _ => None,
    }
}

fn infer_return_type(content: &str) -> Option<String> {
    // Scan only up to the first H2 or H3 section to avoid pulling return
    // descriptions from sub-method blocks in multi-method doc files.
    let h2_pos = content.find("\n## ").unwrap_or(content.len());
    let h3_pos = content.find("\n###").unwrap_or(content.len());
    let scan_end = h2_pos.min(h3_pos);
    let slice = &content[..scan_end];

    // Build two text buffers from prose (skipping code blocks):
    //   full_prose  – every prose line; used for link extraction so that links
    //                 on continuation lines after "returns" are not missed.
    //   returns_ctx – only lines where "returns" begins a sentence (e.g.
    //                 "Returns X", "* Returns X") plus one continuation line;
    //                 used for keyword/nil matching to avoid spurious hits from
    //                 control-flow prose like "when this function returns ...".
    let mut in_code = false;
    let mut full_prose = String::new();
    let mut returns_ctx = String::new();
    let mut prev_had_returns = false;

    for line in slice.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            prev_had_returns = false;
            continue;
        }
        if in_code {
            continue;
        }

        full_prose.push_str(line);
        full_prose.push('\n');

        let lower = line.to_lowercase();
        // Only treat a line as a "returns" line when "returns " is followed by
        // something that describes a type (article, backtick, or keyword) — not
        // a control-flow adverb like "returns successfully" or "returns when".
        let is_returns_line = lower.find("returns ").is_some_and(|pos| {
            let after = lower[pos + "returns ".len()..].trim_start();
            // Use first whitespace-split token so "returns the\n<continuation>"
            // (article at line end) is handled the same as "returns the X".
            let first = after.split_whitespace().next().unwrap_or("");
            after.starts_with('`')
                || matches!(
                    first,
                    "a" | "an"
                        | "the"
                        | "string"
                        | "boolean"
                        | "integer"
                        | "number"
                        | "array"
                        | "table"
                        | "function"
                        | "nil"
                        | "true"
                        | "false"
                )
        });
        if is_returns_line {
            returns_ctx.push_str(line);
            returns_ctx.push('\n');
            // Carry forward one continuation line if this line doesn't end a
            // sentence (e.g. "The return value is an\n[EnvelopeAddress](...)")
            prev_had_returns = !lower.trim_end().ends_with('.');
        } else if prev_had_returns && !line.trim().is_empty() {
            returns_ctx.push_str(line);
            returns_ctx.push('\n');
            prev_had_returns = false;
        } else {
            prev_had_returns = false;
        }
    }

    if returns_ctx.is_empty() {
        return None;
    }

    // 1. Link-based type from full prose (catches links on continuation lines)
    let linked = extract_link_type(&full_prose);

    // 2. Nil: only backtick-quoted `nil` to avoid "non-nil" false positives
    let returns_lower = returns_ctx.to_lowercase();
    let has_nil = returns_lower.contains("`nil`");

    // 3. Keyword types — whole-word search within returns context only
    fn has_word(haystack: &str, word: &str) -> bool {
        haystack
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|w| w == word)
    }

    let keyword_type = if has_word(&returns_lower, "string") {
        Some("string")
    } else if has_word(&returns_lower, "boolean")
        || returns_lower.contains("`true`")
        || returns_lower.contains("`false`")
    {
        Some("boolean")
    } else if has_word(&returns_lower, "integer") || has_word(&returns_lower, "number") {
        Some("number")
    } else if has_word(&returns_lower, "array") {
        Some("any[]")
    } else if has_word(&returns_lower, "table") {
        Some("table")
    } else if has_word(&returns_lower, "function") {
        Some("function")
    } else {
        None
    };

    // When both an array keyword and a link type are found, combine: e.g.
    // "Returns an array of [EnvelopeAddress]..." → `kumomta.Address[]`.
    let combined_type = if keyword_type == Some("any[]") {
        linked
            .as_ref()
            .map(|t| format!("{t}[]"))
            .or_else(|| Some("any[]".to_string()))
    } else {
        linked.or_else(|| keyword_type.map(str::to_string))
    };

    // Combine: resolved type + nil suffix
    match combined_type {
        Some(t) => {
            if has_nil && !t.contains("nil") {
                Some(format!("{t}|nil"))
            } else {
                Some(t)
            }
        }
        None => {
            // Don't emit a standalone `---@return nil` — in LuaCATS that means
            // "function returns nothing", which is misleading for functions that
            // return a typed value OR nil. Suppress nil-only inference entirely.
            None
        }
    }
}

fn infer_type(h2_content: &str, _full_content: &str, param_name: &str) -> (String, bool) {
    let text = h2_content.trim();
    let lower = text.to_lowercase();

    let optional = lower.starts_with("optional");
    let required = lower.starts_with("required");

    // Strip the Required/Optional prefix to find the type word
    let after_qualifier = if optional {
        text.get(8..).unwrap_or("").trim_start()
    } else if required {
        text.get(8..).unwrap_or("").trim_start()
    } else {
        text
    };

    let after_lower = after_qualifier.to_lowercase();

    let lua_type = if after_lower.starts_with("string") || after_lower.starts_with("str ") {
        "string".to_string()
    } else if after_lower.starts_with("boolean") || after_lower.starts_with("bool ") {
        "boolean".to_string()
    } else if after_lower.starts_with("number")
        || after_lower.starts_with("integer")
        || after_lower.starts_with("int ")
    {
        "number".to_string()
    } else if after_lower.starts_with("table") {
        "table".to_string()
    } else if after_lower.starts_with("function") {
        "function".to_string()
    } else if let Some(link_type) = extract_link_type(text) {
        link_type
    } else {
        // Heuristic based on parameter name
        infer_from_name(param_name)
    };

    (lua_type, optional)
}

fn infer_from_name(name: &str) -> String {
    let lower = name.to_lowercase();
    match lower.as_str() {
        // Address-like params
        "envelope" | "sender" | "recipient" => "kumomta.Address|string".to_string(),
        // Message object params
        "msg" | "message" => "kumomta.Message".to_string(),
        // String arrays
        "headers" => "string[]".to_string(),
        // Unambiguously string params
        "domain" | "selector" | "queue" | "tenant" | "campaign" => "string".to_string(),
        // Numeric params
        "ttl" | "port" => "number".to_string(),
        _ => "any".to_string(),
    }
}

fn extract_link_type(content: &str) -> Option<String> {
    let mut pos = 0;
    while pos < content.len() {
        let Some(start) = content[pos..].find('[') else {
            break;
        };
        let abs_start = pos + start;
        let Some(end) = content[abs_start..].find(']') else {
            break;
        };
        let type_name = &content[abs_start + 1..abs_start + end];
        let mapped = match type_name.to_lowercase().as_str() {
            "message" => Some("kumomta.Message"),
            "envelopeaddress" | "address" => Some("kumomta.Address"),
            "keysource" => Some("kumomta.KeySource"),
            "mimepart" => Some("kumomta.MimePart"),
            "headermap" => Some("kumomta.HeaderMap"),
            "header" => Some("kumomta.Header"),
            "addressheader" => Some("kumomta.AddressHeader"),
            _ => None,
        };
        if let Some(t) = mapped {
            return Some(t.to_string());
        }
        pos = abs_start + 1;
    }
    None
}

fn extract_first_code_block(content: &str) -> Option<String> {
    // Only return short code blocks (≤5 lines) to avoid treating
    // multi-line examples as function signatures.
    let mut search_from = 0;
    loop {
        let start_lua = content[search_from..]
            .find("```lua\n")
            .map(|p| (search_from + p, search_from + p + 7));
        let start_plain = content[search_from..]
            .find("```\n")
            .map(|p| (search_from + p, search_from + p + 4));

        let (fence_start, code_start) = match (start_lua, start_plain) {
            (Some(l), Some(p)) if l.0 < p.0 => l,
            (Some(l), None) => l,
            (None, Some(p)) => p,
            (Some(_), Some(p)) => p,
            (None, None) => return None,
        };

        let end_rel = content[code_start..].find("\n```")?;
        let block = &content[code_start..code_start + end_rel];

        // Accept only short blocks (≤5 lines) — these are signatures.
        // Skip long blocks — they are usage examples.
        if block.lines().count() <= 5 {
            return Some(block.to_string());
        }

        // Advance past this long block and keep searching
        search_from = code_start + end_rel + 4;
        if search_from >= content.len() {
            return None;
        }
        // Only accept the first short block if it comes before the H2 sections
        // (i.e. the file has a proper sig block followed by description)
        if content[fence_start..].starts_with("```") {
            let h2_pos = content.find("\n## ");
            if let Some(h2) = h2_pos {
                if fence_start > h2 {
                    return None;
                }
            }
        }
    }
}

fn extract_description(content: &str) -> String {
    let mut lines = content.lines().peekable();
    let mut desc_lines: Vec<&str> = Vec::new();
    let mut in_code = false;
    let mut past_h1 = false;
    let mut past_first_code = false;

    for line in &mut lines {
        if line.starts_with("```") {
            in_code = !in_code;
            if !in_code && !past_first_code {
                past_first_code = true;
            }
            continue;
        }
        if in_code {
            continue;
        }
        if line.starts_with("# ") {
            past_h1 = true;
            continue;
        }
        if !past_h1 {
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        // Skip front-matter markers and macro calls
        if line.starts_with("---") || line.starts_with("{{") || line.starts_with("!!!") {
            continue;
        }
        if line.starts_with("tags:") || line.starts_with(" -") {
            continue;
        }
        if past_first_code {
            desc_lines.push(line);
        }
    }

    // Take first non-empty paragraph
    let text: String = desc_lines
        .iter()
        .take_while(|l| !l.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();

    // Also check for text between H1 and first code block
    if text.is_empty() {
        extract_pre_code_description(content)
    } else {
        text
    }
}

fn extract_pre_code_description(content: &str) -> String {
    let mut lines = content.lines();
    let mut past_h1 = false;
    let mut result = Vec::new();

    for line in &mut lines {
        if line.starts_with("# ") {
            past_h1 = true;
            continue;
        }
        if !past_h1 {
            continue;
        }
        if line.starts_with("```") || line.starts_with("{{") || line.starts_with("---") {
            break;
        }
        if !line.is_empty() {
            result.push(line);
        }
    }

    result.join(" ").trim().to_string()
}

fn extract_bullet_fields(content: &str) -> Vec<DocParam> {
    let mut result = Vec::new();
    let mut in_code = false;

    for line in content.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        // Stop at H2 sections — they're handled by extract_h2_sections.
        if line.starts_with("## ") {
            break;
        }
        // Only match top-level bullets (column 0 only; nested sub-bullets
        // describe sub-fields of a table param and are left out for now).
        let after_marker = if let Some(r) = line.strip_prefix("* `") {
            r
        } else if let Some(r) = line.strip_prefix("- `") {
            r
        } else {
            continue;
        };

        // Extract the backtick-quoted field name.
        let Some(close_tick) = after_marker.find('`') else {
            continue;
        };
        let name = &after_marker[..close_tick];
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }

        // Description: everything after the closing backtick, strip a leading " - ".
        let after_name = after_marker[close_tick + 1..].trim();
        let desc = after_name
            .strip_prefix('-')
            .map(|s| s.trim())
            .unwrap_or(after_name);

        let (lua_type, optional) = infer_type(desc, content, name);
        result.push(DocParam {
            name: name.to_string(),
            lua_type,
            optional,
            description: first_sentence(desc),
        });
    }
    result
}

fn extract_h2_sections(content: &str) -> Vec<(String, String)> {
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_lines: Vec<&str> = Vec::new();
    let mut in_code = false;

    for line in content.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
            if let Some(ref _name) = current_name {
                current_lines.push(line);
            }
            continue;
        }
        if in_code {
            if let Some(ref _name) = current_name {
                current_lines.push(line);
            }
            continue;
        }
        if line.starts_with("## ") {
            if let Some(name) = current_name.take() {
                sections.push((name, current_lines.join("\n").trim().to_string()));
                current_lines.clear();
            }
            // Strip { data-search-exclude } and similar suffixes
            let h2_text = line[3..]
                .split('{')
                .next()
                .unwrap_or(&line[3..])
                .trim()
                .to_string();
            current_name = Some(h2_text);
        } else if let Some(ref _name) = current_name {
            current_lines.push(line);
        }
    }

    if let Some(name) = current_name {
        sections.push((name, current_lines.join("\n").trim().to_string()));
    }

    sections
}

fn first_sentence(text: &str) -> String {
    // Get the first line of prose (not empty, not code), stripping Required/Optional qualifier
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("```") || line.starts_with("{{") {
            continue;
        }
        // Strip leading "Required" / "Optional TYPE" qualifiers so the
        // description starts with the actual explanation.
        let stripped = strip_qualifier_prefix(line);
        let first = stripped.split('.').next().unwrap_or(stripped).trim();
        if first.is_empty() {
            continue;
        }
        return first.to_string();
    }
    String::new()
}

fn strip_qualifier_prefix(s: &str) -> &str {
    let lower = s.to_lowercase();
    for prefix in &[
        "optional string.",
        "optional boolean.",
        "optional number.",
        "optional table.",
        "optional function.",
        "optional.",
        "required string.",
        "required boolean.",
        "required number.",
        "required table.",
        "required function.",
        "required.",
    ] {
        if lower.starts_with(prefix) {
            return s[prefix.len()..].trim_start();
        }
    }
    s
}
