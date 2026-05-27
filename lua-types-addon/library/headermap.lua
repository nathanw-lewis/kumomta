---@meta

---@class kumomta.HeaderMap
local HeaderMap = {}

---@param NAME any
---@param VALUE any
function HeaderMap:append(NAME, VALUE) end

function HeaderMap:bcc() end

function HeaderMap:cc() end

function HeaderMap:comments() end

function HeaderMap:content_disposition() end

function HeaderMap:content_id() end

function HeaderMap:content_transfer_encoding() end

function HeaderMap:content_type() end

function HeaderMap:from() end

---@param NAME any
---@return kumomta.Header|nil
function HeaderMap:get_first_named(NAME) end

---@param OPTIONAL_NAME any
function HeaderMap:iter(OPTIONAL_NAME) end

---@return string|nil
function HeaderMap:message_id() end

function HeaderMap:mime_version() end

---@param NAME any
---@param VALUE any
function HeaderMap:prepend(NAME, VALUE) end

function HeaderMap:references() end

---@param NAME any
function HeaderMap:remove_all_named(NAME) end

function HeaderMap:reply_to() end

function HeaderMap:resent_bcc() end

function HeaderMap:resent_from() end

function HeaderMap:resent_sender() end

function HeaderMap:sender() end

---@param VALUE any
function HeaderMap:set_bcc(VALUE) end

---@param VALUE any
function HeaderMap:set_cc(VALUE) end

---@param VALUE any
function HeaderMap:set_comments(VALUE) end

---@param VALUE any
function HeaderMap:set_content_disposition(VALUE) end

---@param VALUE any
function HeaderMap:set_content_id(VALUE) end

---@param VALUE any
function HeaderMap:set_content_transfer_encoding(VALUE) end

---@param VALUE any
function HeaderMap:set_content_type(VALUE) end

---@param VALUE any
function HeaderMap:set_from(VALUE) end

---@param VALUE any
function HeaderMap:set_message_id(VALUE) end

---@param VALUE any
function HeaderMap:set_mime_version(VALUE) end

---@param VALUE any
function HeaderMap:set_references(VALUE) end

---@param TO any
function HeaderMap:set_reply_to(TO) end

---@param TO any
function HeaderMap:set_resent_bcc(TO) end

---@param TO any
function HeaderMap:set_resent_cc(TO) end

---@param FROM any
function HeaderMap:set_resent_from(FROM) end

---@param VALUE any
function HeaderMap:set_resent_sender(VALUE) end

---@param VALUE any
function HeaderMap:set_resent_to(VALUE) end

---@param VALUE any
function HeaderMap:set_sender(VALUE) end

---@param VALUE any
function HeaderMap:set_subject(VALUE) end

---@param VALUE any
function HeaderMap:set_to(VALUE) end

function HeaderMap:subject() end

function HeaderMap:to() end
