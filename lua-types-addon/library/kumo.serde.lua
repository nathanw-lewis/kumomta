---@meta

---@class kumomta.serde
local M = {}

---@param VALUE any
function M.json_encode(VALUE) end

---@param VALUE any
function M.json_encode_pretty(VALUE) end

---@param FILENAME any
function M.json_load(FILENAME) end

---@param STRING any
function M.json_parse(STRING) end

---@param VALUE any
function M.toml_encode(VALUE) end

---@param VALUE any
function M.toml_encode_pretty(VALUE) end

---@param FILENAME any
function M.toml_load(FILENAME) end

---@param STRING any
function M.toml_parse(STRING) end

---@param VALUE any
function M.yaml_encode(VALUE) end

---@param FILENAME any
function M.yaml_load(FILENAME) end

---@param STRING any
function M.yaml_parse(STRING) end

return M
