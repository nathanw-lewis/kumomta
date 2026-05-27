---@meta

---@class kumomta.Message
local Message = {}

---@param server_id any
---@param results any
function Message:add_authentication_results(server_id, results) end

---@param NAME any
---@param VALUE any
function Message:append_header(NAME, VALUE) end

---@param content any
function Message:append_text_html(content) end

---@param content any
function Message:append_text_plain(content) end

---@param signer any
---@param server_id any
---@param authentication_results any
---@param opt_resolver_name any
function Message:arc_seal(signer, server_id, authentication_results, opt_resolver_name) end

---@param OPT_RESOLVER_NAME any
function Message:arc_verify(OPT_RESOLVER_NAME) end

---@param CHECKS any
---@param FIXES any
---@param OPT_SETTINGS any
function Message:check_fix_conformance(CHECKS, FIXES, OPT_SETTINGS) end

---@param SIGNER any
function Message:dkim_sign(SIGNER) end

---@param OPT_RESOLVER_NAME any
function Message:dkim_verify(OPT_RESOLVER_NAME) end

---@return kumomta.AddressHeader|nil
function Message:from_header() end

---@param NAME any
---@return kumomta.AddressHeader|nil
function Message:get_address_header(NAME) end

function Message:get_all_headers() end

---@param NAME any
---@return table
function Message:get_all_named_header_values(NAME) end

---@return string
function Message:get_data() end

---@param NAME any
function Message:get_first_named_header_value(NAME) end

---@param KEY any
function Message:get_meta(KEY) end

---@return string
function Message:id() end

---@param SPECS any
function Message:import_headers(SPECS) end

---@param HEADER_NAME any
---@param REMOVE any
function Message:import_scheduling_header(HEADER_NAME, REMOVE) end

---@param NAMES any?
function Message:import_x_headers(NAMES) end

function Message:increment_num_attempts() end

---@return number
function Message:num_attempts() end

---@return kumomta.MimePart
function Message:parse_mime() end

---@return table|nil
function Message:parse_rfc3464() end

---@param NAME any
---@param VALUE any
function Message:prepend_header(NAME, VALUE) end

function Message:queue_name() end

---@return kumomta.Address
function Message:recipient() end

---@return kumomta.Address[]
function Message:recipient_list() end

---@param NAME any
function Message:remove_all_named_headers(NAME) end

---@param NAMES any?
function Message:remove_x_headers(NAMES) end

function Message:save() end

---@return kumomta.Address
function Message:sender() end

---@param payload any
function Message:set_data(payload) end

---@param due any
function Message:set_due(due) end

---@param force any
function Message:set_force_sync(force) end

---@param KEY any
---@param VALUE any
function Message:set_meta(KEY, VALUE) end

---@param ENVELOPE kumomta.Address|string
function Message:set_recipient(ENVELOPE) end

---@class kumomta.SetSchedulingParams
---@field first_attempt string? If present, must be an RFC 3339
---@field expires any If present, must be an RFC 3339
---@field dow string String
---@field tz string String
---@field start string String
---@field end string String

---@param PARAMS kumomta.SetSchedulingParams
function Message:set_scheduling(PARAMS) end

---@param ENVELOPE kumomta.Address|string
function Message:set_sender(ENVELOPE) end

function Message:shrink() end

function Message:shrink_data() end

---@return kumomta.AddressHeader|nil
function Message:to_header() end
