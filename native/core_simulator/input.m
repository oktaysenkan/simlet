// Sends touches, keys and buttons to dtuhidd. The message format follows facebook/idb
// (Copyright (c) Meta Platforms, Inc. and affiliates, MIT License).
#import "simulator.h"
#import <dlfcn.h>

static NSString *const kDigitizer = @"com.apple.coredevice.feature.remote.hid.digitizer";

static xpc_object_t envelope(const char *type, xpc_object_t payload, bool barrier) {
  xpc_object_t message = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_string(message, "messageType", type);
  xpc_dictionary_set_bool(message, "isBarrier", barrier);
  xpc_dictionary_set_string(message, "featureIdentifier", kDigitizer.UTF8String);
  xpc_dictionary_set_value(message, "payload", payload);
  return message;
}

static xpc_object_t key_payload(uint64_t usage, bool down) {
  xpc_object_t payload = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_uint64(payload, "usageCode", usage);
  xpc_dictionary_set_uint64(payload, "state", down ? 1 : 2);
  return payload;
}

// dtuhidd only starts, and attaches its touch screen, on the first message; a touch
// sent before that is lost. Key 0 is no key, so the guest sees nothing.
static void wake_input(xpc_connection_t connection) {
  xpc_connection_send_message_with_reply(connection, envelope("IndigoKeyboardButtonEvent", key_payload(0, false), true), NULL, ^(xpc_object_t reply) {
    if (xpc_get_type(reply) == XPC_TYPE_ERROR && reply != XPC_ERROR_CONNECTION_INVALID) fprintf(stderr, "input did not answer: %s\n", xpc_dictionary_get_string(reply, XPC_ERROR_KEY_DESCRIPTION));
  });
}

xpc_connection_t connect_input(id device, NSError **error) {
  xpc_object_t (*endpoint_create)(mach_port_t, uint64_t, uint64_t) = dlsym(RTLD_DEFAULT, "xpc_endpoint_create_mach_port_4sim");
  void (*enable)(xpc_connection_t) = dlsym(RTLD_DEFAULT, "xpc_connection_enable_sim2host_4sim");
  if (!endpoint_create || !enable) return NULL;
  mach_port_t port = ((mach_port_t (*)(id, SEL, id, NSError **))objc_msgSend)(device, SEL_("lookup:error:"), kDigitizer, error);
  if (port == MACH_PORT_NULL) return NULL;
  xpc_object_t endpoint = endpoint_create(port, 0, 0);
  if (!endpoint) return NULL;
  xpc_connection_t connection = xpc_connection_create_from_endpoint(endpoint);
  enable(connection);
  __weak xpc_connection_t weak = connection;
  xpc_connection_set_event_handler(connection, ^(xpc_object_t event) {
    xpc_connection_t strong = weak;
    if (event == XPC_ERROR_CONNECTION_INTERRUPTED && strong) wake_input(strong);
  });
  xpc_connection_resume(connection);
  wake_input(connection);
  return connection;
}

static void send_input(Simulator *sim, const char *type, xpc_object_t payload) {
  if (!sim->input) return;
  xpc_connection_send_message(sim->input, envelope(type, payload, false));
}

bool simulator_has_input(void *handle) { return ((__bridge Simulator *)handle)->input != NULL; }

static xpc_object_t point(double x, double y) {
  xpc_object_t value = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_double(value, "x", x);
  xpc_dictionary_set_double(value, "y", y);
  return value;
}

// phase: 0 start, 1 move, 2 end. x and y run 0...1 from the top left.
// edge: 0 none, else the edge below the picture. The swipe home only starts from this, wherever the touch is;
// swipes from the other edges work without it.
void simulator_touch(void *handle, uint64_t phase, double x, double y, uint64_t edge) {
  xpc_object_t payload = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_value(payload, "pointOne", point(x, y));
  xpc_dictionary_set_uint64(payload, "eventType", phase);
  xpc_dictionary_set_uint64(payload, "edge", edge);
  xpc_dictionary_set_uint64(payload, "target", 0);
  send_input((__bridge Simulator *)handle, "IndigoDigitizerEvent", payload);
}

void simulator_touch_two(void *handle, uint64_t phase, double x1, double y1, double x2, double y2) {
  xpc_object_t payload = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_value(payload, "pointOne", point(x1, y1));
  xpc_dictionary_set_value(payload, "pointTwo", point(x2, y2));
  xpc_dictionary_set_uint64(payload, "eventType", phase);
  xpc_dictionary_set_uint64(payload, "edge", 0);
  xpc_dictionary_set_uint64(payload, "target", 0);
  send_input((__bridge Simulator *)handle, "IndigoDigitizerEvent", payload);
}

void simulator_key(void *handle, uint64_t usage, bool down) {
  send_input((__bridge Simulator *)handle, "IndigoKeyboardButtonEvent", key_payload(usage, down));
}

void simulator_button(void *handle, uint64_t page, uint64_t usage, bool down) {
  xpc_object_t payload = xpc_dictionary_create(NULL, NULL, 0);
  xpc_dictionary_set_uint64(payload, "usagePage", page);
  xpc_dictionary_set_uint64(payload, "usageCode", usage);
  xpc_dictionary_set_uint64(payload, "state", down ? 1 : 2);
  send_input((__bridge Simulator *)handle, "IndigoButtonEvent", payload);
}
