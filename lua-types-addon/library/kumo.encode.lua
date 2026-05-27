---@meta

---@class kumomta.encode
local M = {}

---@param STRING any
---@return string
function M.base32_decode(STRING) end

---@param STRING any
---@return string
function M.base32_encode(STRING) end

---@param STRING any
---@return string
function M.base32_nopad_decode(STRING) end

---@param STRING any
---@return string
function M.base32_nopad_encode(STRING) end

---@param STRING any
---@return string
function M.base32hex_decode(STRING) end

---@param STRING any
---@return string
function M.base32hex_encode(STRING) end

---@param STRING any
---@return string
function M.base32hex_nopad_decode(STRING) end

---@param STRING any
---@return string
function M.base32hex_nopad_encode(STRING) end

---@param STRING any
---@return string
function M.base64_decode(STRING) end

---@param STRING any
---@return string
function M.base64_encode(STRING) end

---@param STRING any
---@return string
function M.base64_nopad_decode(STRING) end

---@param STRING any
---@return string
function M.base64_nopad_encode(STRING) end

---@param STRING any
---@return string
function M.base64url_decode(STRING) end

---@param STRING any
---@return string
function M.base64url_encode(STRING) end

---@param STRING any
---@return string
function M.base64url_nopad_decode(STRING) end

---@param STRING any
---@return string
function M.base64url_nopad_encode(STRING) end

---@param CHARSET any
---@param BINARY_INPUT any
function M.charset_decode(CHARSET, BINARY_INPUT) end

---@param CHARSET any
---@param UTF8_INPUT any
---@param OPT_IGNORE_ERRORS any
function M.charset_encode(CHARSET, UTF8_INPUT, OPT_IGNORE_ERRORS) end

---@param STRING any
---@return string
function M.hex_decode(STRING) end

---@param STRING any
---@return string
function M.hex_encode(STRING) end

return M
