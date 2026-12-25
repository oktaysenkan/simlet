// A connection to a booted simulator, through CoreSimulator (private) and the guest's own
// HID daemon, dtuhidd (Xcode 27).
#import <CoreVideo/CoreVideo.h>
#import <Foundation/Foundation.h>
#import <VideoToolbox/VideoToolbox.h>
#import <objc/message.h>
#import <xpc/xpc.h>

// turns: quarter turns clockwise from the panel to the picture.
typedef void (*FrameCallback)(void *context, CVPixelBufferRef frame, uint64_t changed_at, uint32_t turns);

@interface Simulator : NSObject {
@public
  id device, display;
  NSUUID *observer, *turn_observer;
  dispatch_queue_t queue;
  VTPixelTransferSessionRef transfer;
  CVPixelBufferPoolRef pool;
  size_t width, height;
  VTPixelRotationSessionRef rotation;
  CVPixelBufferPoolRef turned_pool;
  uint32_t turns;
  xpc_connection_t input;
  FrameCallback callback;
  void *context;
  BOOL scheduled, closed;
}
@end
#define SEL_(name) sel_registerName(name)

// screen.m
id find_display(id device);
void watch_display(Simulator *sim);
void unwatch_display(Simulator *sim);

// input.m
xpc_connection_t connect_input(id device, NSError **error);
