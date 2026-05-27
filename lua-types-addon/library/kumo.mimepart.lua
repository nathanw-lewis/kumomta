---@meta

---@class kumomta.mimepart
local M = {}

function M.builder() end

---@param CONTENT_TYPE any
---@param CONTENT any
---@param OPTIONAL_ATTACHMENT_OPTIONS any
function M.new_binary(CONTENT_TYPE, CONTENT, OPTIONAL_ATTACHMENT_OPTIONS) end

---@param CONTENT any
function M.new_html(CONTENT) end

---@param CONTENT_TYPE any
---@param PARTS any
---@param OPTIONAL_BOUNDARY any
function M.new_multipart(CONTENT_TYPE, PARTS, OPTIONAL_BOUNDARY) end

---@param CONTENT_TYPE any
---@param CONTENT any
function M.new_text(CONTENT_TYPE, CONTENT) end

---@param CONTENT any
function M.new_text_plain(CONTENT) end

---@param INPUT any
function M.parse(INPUT) end

return M
