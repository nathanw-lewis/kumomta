---@meta

---@class kumomta
---@field aaa kumomta.aaa
---@field amqp kumomta.amqp
---@field cidr kumomta.cidr
---@field counter_series kumomta.counter_series
---@field crypto kumomta.crypto
---@field digest kumomta.digest
---@field dkim kumomta.dkim
---@field dns kumomta.dns
---@field domain_map kumomta.domain_map
---@field encode kumomta.encode
---@field file_type kumomta.file_type
---@field fs kumomta.fs
---@field http kumomta.http
---@field kafka kumomta.kafka
---@field mimepart kumomta.mimepart
---@field mpsc kumomta.mpsc
---@field nats kumomta.nats
---@field regex_set_map kumomta.regex_set_map
---@field secrets kumomta.secrets
---@field serde kumomta.serde
---@field shaping kumomta.shaping
---@field spf kumomta.spf
---@field time kumomta.time
---@field uuid kumomta.uuid
---@field xfer kumomta.xfer
local M = {}

---@param msg kumomta.Message
---@param opt_params any
function M.apply_supplemental_trace_header(msg, opt_params) end

function M.available_parallelism() end

function M.bump_config_epoch() end

---@param PATH any
function M.configure_accounting_db_path(PATH) end

---@class kumomta.ConfigureBounceClassifierParams
---@field files any required array-style table listing the paths to the set of
---@field back_pressure number? optional integer
---@field pool_size number? optional integer
---@field cache_size number? optional integer
---@field uncategorized_cache_size number? optional integer

---@param PARAMS kumomta.ConfigureBounceClassifierParams
function M.configure_bounce_classifier(PARAMS) end

---@class kumomta.ConfigureLogHookParams
---@field name any Required string naming the hook
---@field deferred_spool any If set to `true`, the generated message will not be immediately saved to the

---@param PARAMS kumomta.ConfigureLogHookParams
function M.configure_log_hook(PARAMS) end

---@class kumomta.ConfigureRedisThrottlesParams

---@param PARAMS kumomta.ConfigureRedisThrottlesParams
function M.configure_redis_throttles(PARAMS) end

---@param CODE any
---@param MESSAGE kumomta.Message
---@param REJECT_OR_DISCONNECT any
function M.disconnect(CODE, MESSAGE, REJECT_OR_DISCONNECT) end

---@return any[]
function M.eval_config_monitor_globs() end

---@param PARAMS any
---@param OPT_ORIG_MSG any
---@param LOG_RECORD any
function M.generate_rfc3464_message(PARAMS, OPT_ORIG_MSG, LOG_RECORD) end

function M.get_memory_hard_limit() end

function M.get_memory_low_thresh() end

function M.get_memory_soft_limit() end

---@param pattern any
---@param relative_to any?
---@param ttl_seconds any?
---@return any[]
function M.glob(pattern, relative_to, ttl_seconds) end

---@param MSG kumomta.Message
function M.inject_message(MSG) end

---@param routing_domain any
---@param egress_source any
---@param site_name any
function M.invoke_get_egress_path_config(routing_domain, egress_source, site_name) end

---@param pool_name any
function M.invoke_get_egress_pool(pool_name) end

---@param source_name any
function M.invoke_get_egress_source(source_name) end

---@param queue_name any
function M.invoke_get_queue_config(queue_name) end

---@param VALUE any
function M.json_encode(VALUE) end

---@param VALUE any
function M.json_encode_pretty(VALUE) end

---@param FILENAME any
function M.json_load(FILENAME) end

---@param STRING any
function M.json_parse(STRING) end

---@param ARGS any
function M.log_debug(ARGS) end

---@param ARGS any
function M.log_error(ARGS) end

---@param ARGS any
function M.log_info(ARGS) end

---@param ARGS any
function M.log_warn(ARGS) end

---@param SENDER kumomta.Address|string
---@param RECIPIENT kumomta.Address|string
---@param BODY any
---@return kumomta.Message
function M.make_message(SENDER, RECIPIENT, BODY) end

---@param NAME any
---@param SPEC any
function M.make_throttle(NAME, SPEC) end

---@param FUNCTION any
---@param PARAMS any
---@return function
function M.memoize(FUNCTION, PARAMS) end

---@param EVENT any
---@param FUNCTION any
function M.on(EVENT, FUNCTION) end

---@param path any
---@return any[]
function M.read_dir(path) end

---@param CODE any
---@param MESSAGE kumomta.Message
function M.reject(CODE, MESSAGE) end

---@param GLOBS any
function M.set_config_monitor_globs(GLOBS) end

---@param FILTER any
function M.set_diagnostic_log_filter(FILTER) end

---@param SPEC any
function M.set_httpinject_recipient_rate_limit(SPEC) end

---@param N any
function M.set_httpinject_threads(N) end

---@param N any
function M.set_logging_threads(N) end

---@param NAME any
---@param CAPACITY any
function M.set_lruttl_cache_capacity(NAME, CAPACITY) end

---@param seconds any
function M.set_max_lua_context_age(seconds) end

---@param limit any
function M.set_max_lua_context_use_count(limit) end

---@param limit any
function M.set_max_spare_lua_contexts(limit) end

---@param LIMIT any
function M.set_memory_hard_limit(LIMIT) end

---@param THRESH any
function M.set_memory_low_thresh(THRESH) end

---@param LIMIT any
function M.set_memory_soft_limit(LIMIT) end

---@param N any
function M.set_qmaint_threads(N) end

---@param N any
function M.set_ready_qmaint_threads(N) end

---@param N any
function M.set_readyq_threads(N) end

---@param N any
function M.set_smtpsrv_threads(N) end

---@param N any
function M.set_spoolin_threads(N) end

---@param SECONDS any
function M.sleep(SECONDS) end

---@class kumomta.SpawnTaskParams
---@field event_name any the name of the event which should be triggered in
---@field args any an optional value that is passed to the event handler

---@param PARAMS kumomta.SpawnTaskParams
function M.spawn_task(PARAMS) end

---@param VALUE any
function M.toml_encode(VALUE) end

---@param VALUE any
function M.toml_encode_pretty(VALUE) end

---@param FILENAME any
function M.toml_load(FILENAME) end

---@param STRING any
function M.toml_parse(STRING) end

---@param pattern any
---@param relative_to any?
---@return any[]
function M.uncached_glob(pattern, relative_to) end

return M
