# kumomta Lua Type Stubs

LuaCATS type annotations for the kumomta Lua API, compatible with
[lua-language-server](https://github.com/LuaLS/lua-language-server) (sumneko).

## What you get

- Autocomplete for all `kumo.*` module functions
- Typed method signatures on `kumomta.Message`, `kumomta.Address`, `kumomta.MimePart`, etc.
- `---@field` definitions for table constructor params (e.g. `kumo.dkim.rsa_sha256_signer { ... }`)
- Hover documentation pulled from the kumomta reference docs

## Installation

Full install instructions for VS Code, Neovim, IntelliJ (EmmyLua), and other
editors live in the [KumoMTA docs → Lua Fundamentals → Editor support](https://docs.kumomta.com/userguide/general/lua/#editor-support).

## Regenerating

Run `cargo run -p lua-stubgen` after updating documentation to keep stubs in sync.
