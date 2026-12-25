#import "simulator.h"
#import <dlfcn.h>

@implementation Simulator
@end

static void set_error(char *out, size_t size, NSString *message) { strlcpy(out, message.UTF8String ?: "unknown error", size); }

static id find_device(NSString *developer_dir, NSString *udid, NSError **error) {
  dlopen("/Library/Developer/PrivateFrameworks/CoreSimulator.framework/CoreSimulator", RTLD_NOW);
  Class context_class = NSClassFromString(@"SimServiceContext");
  if (!context_class) return nil;
  id context = ((id (*)(id, SEL, id, NSError **))objc_msgSend)(context_class, SEL_("sharedServiceContextForDeveloperDir:error:"), developer_dir, error);
  id set = ((id (*)(id, SEL, NSError **))objc_msgSend)(context, SEL_("defaultDeviceSetWithError:"), error);
  for (id device in ((NSArray * (*)(id, SEL)) objc_msgSend)(set, SEL_("devices"))) {
    if ([((NSUUID * (*)(id, SEL)) objc_msgSend)(device, SEL_("UDID")).UUIDString isEqualToString:udid]) return device;
  }
  return nil;
}

void *simulator_open(const char *developer_dir, const char *udid, FrameCallback callback, void *context, char *error_out, size_t error_size) {
  @autoreleasepool {
    NSError *error = nil;
    Simulator *sim = [Simulator new];
    sim->device = find_device(@(developer_dir), @(udid), &error);
    if (!sim->device) return set_error(error_out, error_size, error.localizedDescription ?: @"CoreSimulator does not know this simulator."), NULL;
    sim->display = find_display(sim->device);
    if (!sim->display) return set_error(error_out, error_size, @"The simulator has no screen yet. Is it booted?"), NULL;
    sim->callback = callback;
    sim->context = context;
    sim->input = connect_input(sim->device, &error);
    if (!sim->input) fprintf(stderr, "input unavailable: %s\n", error.localizedDescription.UTF8String ?: "no HID service");
    watch_display(sim);
    return (void *)CFBridgingRetain(sim);
  }
}

void simulator_close(void *handle) {
  Simulator *sim = CFBridgingRelease(handle);
  unwatch_display(sim);
  if (sim->input) xpc_connection_cancel(sim->input);
}
