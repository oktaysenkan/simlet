// Turns every change of the simulator's screen into a frame that GPUI can draw.
#import "simulator.h"
#import <IOSurface/IOSurface.h>
#import <mach/mach_time.h>

static IOSurfaceRef surface_of(id display) {
  return (__bridge IOSurfaceRef)((id (*)(id, SEL))objc_msgSend)(display, SEL_("framebufferSurface"));
}

id find_display(id device) {
  id io = ((id (*)(id, SEL))objc_msgSend)(device, SEL_("io"));
  for (id port in ((NSArray * (*)(id, SEL)) objc_msgSend)(io, SEL_("ioPorts"))) {
    if (![port respondsToSelector:SEL_("descriptor")]) continue;
    id descriptor = ((id (*)(id, SEL))objc_msgSend)(port, SEL_("descriptor"));
    if ([descriptor respondsToSelector:SEL_("framebufferSurface")] && surface_of(descriptor)) return descriptor;
  }
  return nil;
}

static CVPixelBufferPoolRef make_pool(size_t width, size_t height) {
  // The only format GPUI draws as a surface.
  NSDictionary *attributes = @{
    (id)kCVPixelBufferPixelFormatTypeKey : @(kCVPixelFormatType_420YpCbCr8BiPlanarFullRange),
    (id)kCVPixelBufferWidthKey : @(width),
    (id)kCVPixelBufferHeightKey : @(height),
    (id)kCVPixelBufferIOSurfacePropertiesKey : @{},
    (id)kCVPixelBufferMetalCompatibilityKey : @YES,
  };
  CVPixelBufferPoolRef pool = NULL;
  CVPixelBufferPoolCreate(NULL, NULL, (__bridge CFDictionaryRef)attributes, &pool);
  return pool;
}

static BOOL prepare(Simulator *sim, size_t width, size_t height) {
  if (sim->pool && sim->width == width && sim->height == height) return YES;
  if (sim->pool) CVPixelBufferPoolRelease(sim->pool);
  if (sim->turned_pool) CVPixelBufferPoolRelease(sim->turned_pool);
  sim->width = width;
  sim->height = height;
  sim->pool = make_pool(width, height);
  sim->turned_pool = make_pool(height, width);
  return sim->pool && sim->turned_pool;
}

// The panel never turns; the simulator only says which way up its interface is.
static uint32_t turns_of(id properties) {
  if (![properties respondsToSelector:SEL_("uiOrientation")]) return 0;
  switch (((uint32_t (*)(id, SEL))objc_msgSend)(properties, SEL_("uiOrientation"))) {
    case 2: return 2;
    case 3: return 1;
    case 4: return 3;
    default: return 0;
  }
}

static CVPixelBufferRef turned(Simulator *sim, CVPixelBufferRef frame, uint32_t turns) {
  CFStringRef rotations[] = {kVTRotation_0, kVTRotation_CW90, kVTRotation_180, kVTRotation_CCW90};
  CVPixelBufferRef result = NULL;
  if (CVPixelBufferPoolCreatePixelBuffer(NULL, turns % 2 ? sim->turned_pool : sim->pool, &result) != kCVReturnSuccess) return NULL;
  VTSessionSetProperty(sim->rotation, kVTPixelRotationPropertyKey_Rotation, rotations[turns]);
  if (VTPixelRotationSessionRotateImage(sim->rotation, frame, result) == noErr) return result;
  CVPixelBufferRelease(result);
  return NULL;
}

static void deliver(Simulator *sim, uint64_t changed_at) {
  if (sim->closed) return;
  IOSurfaceRef surface = surface_of(sim->display);
  if (!surface || !prepare(sim, IOSurfaceGetWidth(surface), IOSurfaceGetHeight(surface))) return;
  CVPixelBufferRef source = NULL, frame = NULL;
  if (CVPixelBufferCreateWithIOSurface(NULL, surface, NULL, &source) != kCVReturnSuccess) return;
  uint32_t turns = sim->turns;
  if (CVPixelBufferPoolCreatePixelBuffer(NULL, sim->pool, &frame) == kCVReturnSuccess && VTPixelTransferSessionTransferImage(sim->transfer, source, frame) != noErr) {
    CVPixelBufferRelease(frame);
    frame = NULL;
  }
  CVPixelBufferRelease(source);
  if (frame && turns) {
    CVPixelBufferRef upright = turned(sim, frame, turns);
    CVPixelBufferRelease(frame);
    frame = upright;
  }
  if (frame) sim->callback(sim->context, frame, changed_at, turns);
}

// Changes arrive in bursts; one pending delivery reads whatever is newest.
static void changed(Simulator *sim) {
  uint64_t now = mach_absolute_time();
  @synchronized(sim) {
    if (sim->scheduled) return;
    sim->scheduled = YES;
  }
  dispatch_async(sim->queue, ^{
    @synchronized(sim) { sim->scheduled = NO; }
    deliver(sim, now);
  });
}

void watch_display(Simulator *sim) {
  sim->observer = [NSUUID UUID];
  // Its own id: a second registration under one id replaces the first.
  sim->turn_observer = [NSUUID UUID];
  sim->queue = dispatch_queue_create("gpui-sim.frames", dispatch_queue_attr_make_with_qos_class(DISPATCH_QUEUE_SERIAL, QOS_CLASS_USER_INTERACTIVE, 0));
  VTPixelTransferSessionCreate(NULL, &sim->transfer);
  VTSessionSetProperty(sim->transfer, kVTPixelTransferPropertyKey_RealTime, kCFBooleanTrue);
  // GPUI's surface shader converts back with the BT.601 matrix.
  VTSessionSetProperty(sim->transfer, kVTPixelTransferPropertyKey_DestinationYCbCrMatrix, kCVImageBufferYCbCrMatrix_ITU_R_601_4);
  VTPixelRotationSessionCreate(NULL, &sim->rotation);
  sim->turns = turns_of(((id (*)(id, SEL))objc_msgSend)(sim->display, SEL_("screenProperties")));
  __weak Simulator *weak = sim;
  ((void (*)(id, SEL, id, id))objc_msgSend)(sim->display, SEL_("registerCallbackWithUUID:damageRectanglesCallback:"), sim->observer, ^(__unused NSArray *rects) {
    Simulator *strong = weak;
    if (strong) changed(strong);
  });
  // Rotation and display changes replace the surface without damaging it.
  ((void (*)(id, SEL, id, id))objc_msgSend)(sim->display, SEL_("registerCallbackWithUUID:ioSurfacesChangeCallback:"), sim->observer, ^(__unused id framebuffer, __unused id masked) {
    Simulator *strong = weak;
    if (strong) changed(strong);
  });
  SEL watch_screen = SEL_("registerScreenCallbacksWithUUID:callbackQueue:frameCallback:surfacesChangedCallback:propertiesChangedCallback:");
  if ([sim->display respondsToSelector:watch_screen]) {
    ((void (*)(id, SEL, id, id, id, id, id))objc_msgSend)(sim->display, watch_screen, sim->turn_observer, sim->queue, ^{}, ^(__unused id framebuffer, __unused id masked) {}, ^(id properties) {
      Simulator *strong = weak;
      if (!strong) return;
      strong->turns = turns_of(properties);
      changed(strong);
    });
  }
  changed(sim);
}

void unwatch_display(Simulator *sim) {
  ((void (*)(id, SEL, id))objc_msgSend)(sim->display, SEL_("unregisterDamageRectanglesCallbackWithUUID:"), sim->observer);
  ((void (*)(id, SEL, id))objc_msgSend)(sim->display, SEL_("unregisterIOSurfacesChangeCallbackWithUUID:"), sim->observer);
  if ([sim->display respondsToSelector:SEL_("unregisterScreenCallbacksWithUUID:")]) ((void (*)(id, SEL, id))objc_msgSend)(sim->display, SEL_("unregisterScreenCallbacksWithUUID:"), sim->turn_observer);
  // After this no callback can run, so the caller may free its context.
  dispatch_sync(sim->queue, ^{ sim->closed = YES; });
  if (sim->pool) CVPixelBufferPoolRelease(sim->pool);
  if (sim->turned_pool) CVPixelBufferPoolRelease(sim->turned_pool);
  if (sim->transfer) CFRelease(sim->transfer);
  if (sim->rotation) CFRelease(sim->rotation);
}

double simulator_ms_since(uint64_t then) {
  static mach_timebase_info_data_t base;
  if (!base.denom) mach_timebase_info(&base);
  return (double)(mach_absolute_time() - then) * base.numer / base.denom / 1e6;
}
