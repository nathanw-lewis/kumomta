---@meta

---@class kumomta.dns
local M = {}

---@class kumomta.ConfigureResolverParams
---@field name_servers any required; a list of name servers
---@field domain string? optional; the local dns domain name to append to names
---@field search any? optional; list of additional search domains
---@field options any a lua table listing out additional resolver options

---@param PARAMS kumomta.ConfigureResolverParams
function M.configure_resolver(PARAMS) end

---@class kumomta.ConfigureUnboundResolverParams

---@param PARAMS kumomta.ConfigureUnboundResolverParams
function M.configure_unbound_resolver(PARAMS) end

---@param NAME any
---@param CONFIG any
function M.define_resolver(NAME, CONFIG) end

---@param NAME any
---@param OPT_RESOLVER_NAME any
---@param OPT_STRATEGY any
---@return any[]
function M.lookup_addr(NAME, OPT_RESOLVER_NAME, OPT_STRATEGY) end

---@param DOMAIN string
---@return table
function M.lookup_mx(DOMAIN) end

---@param IP any
---@param OPT_RESOLVER_NAME any
---@return any[]
function M.lookup_ptr(IP, OPT_RESOLVER_NAME) end

---@param DOMAIN string
---@param OPT_RESOLVER_NAME any
---@return any[]
function M.lookup_txt(DOMAIN, OPT_RESOLVER_NAME) end

---@param IP any
function M.ptr_host(IP) end

---@param IP any
---@param BASE_DOMAIN any
---@param OPT_RESOLVER_NAME any
function M.rbl_lookup(IP, BASE_DOMAIN, OPT_RESOLVER_NAME) end

---@param IP any
function M.reverse_ip(IP) end

---@param LIMIT any
function M.set_mx_concurrency_limit(LIMIT) end

---@param DURATION any
function M.set_mx_negative_cache_ttl(DURATION) end

---@param DURATION any
function M.set_mx_timeout(DURATION) end

return M
