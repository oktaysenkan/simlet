// Keeps this app's window over an area of another app's window: moving with it, and
// gone whenever it is.
#import <AppKit/AppKit.h>

typedef struct {
  double right, bottom, width, height;
} DockArea;

static NSWindow *docked;
static NSString *host_bundle;
static NSRunningApplication *host;
static DockArea area;
static double aspect;
static BOOL wanted;
static NSTimer *timer;

static void follow_host(void) {
  if (!host || host.terminated) host = [NSRunningApplication runningApplicationsWithBundleIdentifier:host_bundle].firstObject;
  NSArray<NSDictionary *> *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
  CGRect frame = CGRectNull;
  NSInteger number = 0, previous = 0, above = 0;
  for (NSDictionary *window in windows) {
    if ([window[(id)kCGWindowLayer] intValue] != 0) continue;
    CGRect bounds;
    CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)window[(id)kCGWindowBounds], &bounds);
    BOOL is_host = host && [window[(id)kCGWindowOwnerPID] intValue] == host.processIdentifier;
    if (is_host && (CGRectIsNull(frame) || bounds.size.width * bounds.size.height > frame.size.width * frame.size.height)) {
      frame = bounds;
      number = [window[(id)kCGWindowNumber] integerValue];
      above = previous;
    }
    previous = [window[(id)kCGWindowNumber] integerValue];
  }
  if (!number || !wanted || aspect <= 0 || area.width <= 0 || area.height <= 0) {
    if (docked.visible) [docked orderOut:nil];
    return;
  }
  double width = floor(fmin(area.width, area.height * aspect)), height = floor(width / aspect);
  double x = CGRectGetMaxX(frame) - area.right - area.width + floor((area.width - width) / 2);
  double top = CGRectGetMaxY(frame) - area.bottom - area.height;
  NSRect target = NSMakeRect(x, NSMaxY(NSScreen.screens.firstObject.frame) - top - height, width, height);
  if (!NSEqualRects(docked.frame, target)) {
    [docked setFrame:target display:YES];
    docked.contentView.layer.cornerRadius = width * 0.12;
  }
  // A click brings the host to the front of its level, over this window. While the host
  // is in use this window floats a level higher; otherwise other apps must cover both.
  NSWindowLevel level = host.active || NSApp.active ? NSFloatingWindowLevel : NSNormalWindowLevel;
  BOOL moved = docked.level != level;
  if (moved) docked.level = level;
  if (level == NSFloatingWindowLevel) {
    if (!docked.visible) [docked orderFrontRegardless];
  } else if (moved || !docked.visible || above != docked.windowNumber) [docked orderWindow:NSWindowAbove relativeTo:number];
}

// GPUI ignores a window's new size while it is in the middle of an update, which is
// where these calls come from.
static void follow_host_later(void) {
  dispatch_async(dispatch_get_main_queue(), ^{ follow_host(); });
}

void dock_start(void *view, const char *bundle_id) {
  docked = ((__bridge NSView *)view).window;
  host_bundle = @(bundle_id);
  NSApp.activationPolicy = NSApplicationActivationPolicyAccessory;
  docked.styleMask = NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel;
  docked.level = NSNormalWindowLevel;
  docked.hidesOnDeactivate = NO;
  docked.hasShadow = NO;
  docked.animationBehavior = NSWindowAnimationBehaviorNone;
  docked.contentView.wantsLayer = YES;
  docked.contentView.layer.masksToBounds = YES;
}

void dock_set_area(double right, double bottom, double width, double height) {
  area = (DockArea){right, bottom, width, height};
  if (docked) follow_host_later();
}

void dock_set_aspect(double value) { aspect = value; }

void dock_set_visible(bool visible) {
  wanted = visible;
  [timer invalidate];
  timer = nil;
  if (!docked) return;
  follow_host_later();
  if (!visible) return;
  timer = [NSTimer timerWithTimeInterval:1.0 / 60 repeats:YES block:^(__unused NSTimer *t) { follow_host(); }];
  [NSRunLoop.mainRunLoop addTimer:timer forMode:NSRunLoopCommonModes];
}
