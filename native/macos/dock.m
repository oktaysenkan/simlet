// Keeps this app's window over an area of another app's window: moving with it, and
// gone whenever it is.
#import <AppKit/AppKit.h>

typedef struct {
  double right, bottom, width, height;
} DockArea;

static NSWindow *docked;
static NSString *host_id;
static NSRunningApplication *host;
static DockArea area;
static double aspect, corner_share;
static BOOL wanted, centered;
static NSTimer *timer;

// In ticks of the timer. The host's window plays no part in a full screen transition: macOS
// shows a stand-in of its own for about half a second, which never moves.
static const int SETTLED_AFTER = 6, OTHER_WINDOW_SETTLED_AFTER = 60;
static CGRect settled, last;
static NSInteger settled_number, last_number;
static int unchanged;
static BOOL in_transition;

// Minimising, restoring and zooming scale the host's window, which macOS reports as a new frame
// at every step. All four edges move then; a resize by hand leaves one in place each way.
static BOOL every_edge_moved(CGRect from, CGRect to) {
  return fabs(CGRectGetMinX(from) - CGRectGetMinX(to)) > 1 && fabs(CGRectGetMaxX(from) - CGRectGetMaxX(to)) > 1 &&
         fabs(CGRectGetMinY(from) - CGRectGetMinY(to)) > 1 && fabs(CGRectGetMaxY(from) - CGRectGetMaxY(to)) > 1;
}

static BOOL is_in_transition(NSInteger number, CGRect frame) {
  unchanged = number == last_number && CGRectEqualToRect(frame, last) ? unchanged + 1 : 0;
  last = frame;
  last_number = number;
  BOOL same_window = number == settled_number;
  BOOL same_size = fabs(frame.size.width - settled.size.width) <= 1 && fabs(frame.size.height - settled.size.height) <= 1;
  BOOL only_moved = same_window && same_size;
  BOOL has_settled = unchanged >= (same_window ? SETTLED_AFTER : OTHER_WINDOW_SETTLED_AFTER);
  if (!settled_number || only_moved || has_settled) {
    settled = frame;
    settled_number = number;
    return in_transition = NO;
  }
  return in_transition = in_transition || !same_window || every_edge_moved(settled, frame);
}

static NSRunningApplication *find_host(void) {
  pid_t pid = host_id.intValue;
  if (pid > 0) return [NSRunningApplication runningApplicationWithProcessIdentifier:pid];
  return [NSRunningApplication runningApplicationsWithBundleIdentifier:host_id].firstObject;
}

static void follow_host(void) {
  if (!host || host.terminated) host = find_host();
  NSArray<NSDictionary *> *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
  CGRect frame = CGRectNull;
  NSInteger number = 0;
  // Other simulators may be docked to the same host, so they may lie between it and this window.
  BOOL seen = NO, covered = NO, in_place = NO;
  for (NSDictionary *window in windows) {
    if ([window[(id)kCGWindowLayer] intValue] != 0) continue;
    CGRect bounds;
    CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)window[(id)kCGWindowBounds], &bounds);
    BOOL is_host = host && [window[(id)kCGWindowOwnerPID] intValue] == host.processIdentifier;
    if (is_host && (CGRectIsNull(frame) || bounds.size.width * bounds.size.height > frame.size.width * frame.size.height)) {
      frame = bounds;
      number = [window[(id)kCGWindowNumber] integerValue];
      in_place = seen && !covered;
    }
    if ([window[(id)kCGWindowNumber] integerValue] == docked.windowNumber) seen = YES;
    else if (![window[(id)kCGWindowOwnerName] isEqual:NSProcessInfo.processInfo.processName]) covered = seen;
  }
  BOOL has_place = number && !is_in_transition(number, frame);
  if (!has_place || !wanted || aspect <= 0 || area.width <= 0 || area.height <= 0) {
    if (docked.visible) [docked orderOut:nil];
    return;
  }
  double width = floor(fmin(area.width, area.height * aspect)), height = floor(width / aspect);
  double x = CGRectGetMaxX(frame) - area.right - area.width + floor((area.width - width) / 2);
  double top = CGRectGetMaxY(frame) - area.bottom - area.height + (centered ? floor((area.height - height) / 2) : 0);
  NSRect target = NSMakeRect(x, NSMaxY(NSScreen.screens.firstObject.frame) - top - height, width, height);
  if (!NSEqualRects(docked.frame, target)) {
    [docked setFrame:target display:YES];
    docked.contentView.layer.cornerRadius = fmin(width, height) * corner_share;
  }
  // A click brings the host to the front of its level, over this window. While the host
  // is in use this window floats a level higher; otherwise other apps must cover both.
  NSWindowLevel level = host.active || NSApp.active ? NSFloatingWindowLevel : NSNormalWindowLevel;
  BOOL moved = docked.level != level;
  if (moved) docked.level = level;
  if (level == NSFloatingWindowLevel) {
    if (!docked.visible) [docked orderFrontRegardless];
  } else if (moved || !docked.visible || !in_place) [docked orderWindow:NSWindowAbove relativeTo:number];
}

// GPUI ignores a window's new size while it is in the middle of an update, which is
// where these calls come from.
static void follow_host_later(void) {
  dispatch_async(dispatch_get_main_queue(), ^{ follow_host(); });
}

void dock_start(void *view, const char *host_name) {
  docked = ((__bridge NSView *)view).window;
  host_id = @(host_name);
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

void dock_set_centered(BOOL is_centered) {
  centered = is_centered;
  if (docked) follow_host_later();
}

void dock_set_shape(double new_aspect, double new_corner_share) {
  aspect = new_aspect;
  corner_share = new_corner_share;
}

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
