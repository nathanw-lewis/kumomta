---@meta

---@class string
local M = {}

---@param STRING any
---@param SUFFIX any
---@return string
function M.ends_with(STRING, SUFFIX) end

---@param NAME any
---@param SOURCE any
---@param CONTEXT any
---@param OPT_DIALECT any
function M.eval_template(NAME, SOURCE, CONTEXT, OPT_DIALECT) end

---@param TEXT any
function M.normalize_smtp_response(TEXT) end

---@param STRING any
function M.psl_domain(STRING) end

---@param STRING any
function M.psl_suffix(STRING) end

---@param STRING any
---@param FROM any
---@param TO any
---@return string
function M.replace(STRING, FROM, TO) end

---@param STRING any
---@param FROM any
---@param TO any
---@param COUNT any
---@return string
function M.replacen(STRING, FROM, TO, COUNT) end

---@param STRING any
---@param PATTERN any
function M.rsplit(STRING, PATTERN) end

---@param STRING any
---@param LIMIT any
---@param PATTERN any
function M.rsplitn(STRING, LIMIT, PATTERN) end

---@param STRING any
---@param PATTERN any
function M.split(STRING, PATTERN) end

---@param STRING any
function M.split_ascii_whitespace(STRING) end

---@param STRING any
function M.split_whitespace(STRING) end

---@param STRING any
---@param LIMIT any
---@param PATTERN any
function M.splitn(STRING, LIMIT, PATTERN) end

---@param STRING any
---@param PREFIX any
---@return string
function M.starts_with(STRING, PREFIX) end

---@param STRING any
---@return string
function M.trim(STRING) end

---@param STRING any
---@return string
function M.trim_end(STRING) end

---@param STRING any
---@return string
function M.trim_start(STRING) end

---@param TEXT any
---@param SOFT_LIMIT any
---@param HARD_LIMIT any
function M.wrap(TEXT, SOFT_LIMIT, HARD_LIMIT) end

return M
