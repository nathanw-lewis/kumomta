# Lua Fundamentals

Lua is Portuguese for moon.  It is also the name of the scripting language we use in KumoMTA. Because it is a name, Lua is always capitalized.

Understanding Lua is not required to deploy and use KumoMTA, but it will help you leverage the full power of this incredibly flexible system. Lua is easy to learn, easy to read, and easy to implement.

You can find many resources at the [official Lua [site](https://www.lua.org/home.html) including online documentation and physical reference books.

Here is a simplified primer to help you read the KumoMTA script/configs:

```lua
-- A single line comment in Lua is 2 dashes (--)

--[[ A multi line comment in Lua
     is framed in 2 dashes and 2 square brackets
   ]]
--
```

```lua
local myvar
local myvar = 32
```

Global variables are implied by excluding the word "local".

```lua
myvar = 32 -- this is a GLOBAL variable
```

!!! danger
    In KumoMTA, variables should always be declared as "local" unless you intend for the value to be constant for the life of the program.

    The concurrency model used by KumoMTA means that global variables can be
    shared in unpredictable ways. If you need to share values that change
    across the life of the program, you should use a data store such as
    [sqlite](../../reference/sqlite/index.md) or
    [redis](../../reference/redis/index.md).

Lua supports the following relational operators:

| Symbol | Meaning                  |
| ------ | ------------------------ |
| ==     | equality                 |
| ~=     | inequality               |
| <      | less than                |
| >      | greater than             |
| <=     | less than or equal to    |
| >=     | greater than or equal to |

You can concatenate strings with two dots surrounded by spaces.

```lua
print('This' .. ' is ' .. 'true.')
```

Functions, conditionals, and loops always end with "end"

```lua
if x == 2 then
  y = 6
end

function dostuff(things)
  print(things)
end
```

## Editor support

KumoMTA ships LuaCATS type stubs for the full Lua API in the `lua-types-addon/`
directory of the repository. Pointing your Lua language server at them gives
autocomplete, hover documentation, and type warnings as you write KumoMTA
configs.

### VS Code

Install the [Lua extension](https://marketplace.visualstudio.com/items?itemName=sumneko.lua)
by sumneko, then add the following to `.vscode/settings.json` in your project
(replace the path with the absolute path to your KumoMTA checkout):

```json
{
  "Lua.workspace.library": ["/path/to/kumomta/lua-types-addon/library"]
}
```

Or add it to your user `settings.json` for a global install.

### Neovim (lspconfig)

```lua
require('lspconfig').lua_ls.setup {
  settings = {
    Lua = {
      workspace = {
        library = { "/path/to/kumomta/lua-types-addon/library" }
      }
    }
  }
}
```

### IntelliJ (EmmyLua)

Install the **EmmyLua Analyzer Rust** plugin (by CppCXY) for best LuaCATS
compatibility. The original EmmyLua plugin (by tangzx) also works but may
surface `local M` as a spurious completion for module stubs.

IntelliJ doesn't read `Lua.workspace.library`; attach the stubs as a source
root instead.

**Option A — Sources Root (simplest):** right-click `lua-types-addon/library/`
in the Project view → **Mark Directory As → Sources Root**. If the directory is
outside your project, go to File → Project Structure → Modules → Add Content
Root, then mark `library/` as Sources Root there.

**Option B — `.emmyrc.json` (portable):** create this file at your project root:

```json
{
  "workspace": {
    "library": ["/abs/path/to/kumomta/lua-types-addon/library"]
  }
}
```

EmmyLua Analyzer Rust picks up `workspace.library`; the older plugin requires
Option A.

### Other editors

Point your lua-language-server instance at the `library/` subdirectory using
the `Lua.workspace.library` setting.

### Regenerating

If you are working from a KumoMTA source checkout and have updated the
reference docs, regenerate the stubs with:

```bash
cargo run -p lua-stubgen
```
