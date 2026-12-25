#import <AppKit/AppKit.h>

// The key's position on the keyboard. The simulator applies its own layout to it.
int system_current_key_code(void) {
  NSEvent *event = NSApp.currentEvent;
  if (event.type != NSEventTypeKeyDown && event.type != NSEventTypeKeyUp) return -1;
  return event.keyCode;
}

bool system_reduced_motion(void) { return NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion; }

void desktop_timestamp(char *out, size_t size) {
  NSDateFormatter *formatter = [NSDateFormatter new];
  formatter.locale = [NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"];
  formatter.dateFormat = @"yyyy-MM-dd 'at' HH.mm.ss";
  strlcpy(out, [formatter stringFromDate:NSDate.date].UTF8String, size);
}
