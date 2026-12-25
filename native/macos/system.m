#import <AppKit/AppKit.h>

// The key's position on the keyboard. The simulator applies its own layout to it.
int system_current_key_code(void) {
  NSEvent *event = NSApp.currentEvent;
  if (event.type != NSEventTypeKeyDown && event.type != NSEventTypeKeyUp) return -1;
  return event.keyCode;
}

bool system_reduced_motion(void) { return NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion; }
