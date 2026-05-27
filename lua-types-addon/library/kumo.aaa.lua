---@meta

---@class kumomta.aaa
local M = {}

---@param PARAMS any
function M.configure_acct_log(PARAMS) end

---@param KEYSOURCE any
function M.load_acl_map(KEYSOURCE) end

---@param RULES any
function M.make_access_control_list(RULES) end

---@param LOCAL_ADDR any
---@param HTTP_URL any
function M.make_http_url_resource(LOCAL_ADDR, HTTP_URL) end

---@param RESOURCE any
---@param AUTH_INFO any
---@param PRIVILEGE any
function M.query_resource_access(RESOURCE, AUTH_INFO, PRIVILEGE) end

---@param INPUT any
function M.set_acl_cache_ttl(INPUT) end

---@param INPUT any
function M.set_check_cache_ttl(INPUT) end

---@param value any
function M.set_fall_back_to_acl_map(value) end

return M
