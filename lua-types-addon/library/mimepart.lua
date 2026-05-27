---@meta

---@class kumomta.MimePart
---@field body string
---@field headers kumomta.HeaderMap
---@field id string
local MimePart = {}

---@param PART any
function MimePart:append_part(PART) end

function MimePart:get_simple_structure() end

function MimePart:rebuild() end

---@param CONTENT any
---@param OPTIONAL_CONTENT_TYPE any
function MimePart:replace_body(CONTENT, OPTIONAL_CONTENT_TYPE) end
