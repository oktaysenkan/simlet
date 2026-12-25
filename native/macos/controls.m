// The window's controls: the system's own glass buttons.
#import <AppKit/AppKit.h>

typedef void (*Pressed)(void *context, int64_t control);

// `Control::from_number` in src/presentation/macos/controls.rs reads these.
enum { CONTROL_HOME = 1, CONTROL_PICKER = 2, CONTROL_SCREENSHOT = 3, CONTROL_RECORD = 4, CONTROL_ROTATE = 5 };

@interface Controls : NSObject
@property(strong) NSButton *picker;
@property(strong) NSStackView *bar;
@property(strong) NSButton *screenshot;
@property(strong) NSButton *record;
@property Pressed pressed;
@property void *context;
@end

@implementation Controls

- (NSImage *)symbol:(NSString *)name size:(CGFloat)size {
  NSImageSymbolConfiguration *configuration = [NSImageSymbolConfiguration configurationWithPointSize:size weight:NSFontWeightMedium];
  return [[NSImage imageWithSystemSymbolName:name accessibilityDescription:nil] imageWithSymbolConfiguration:configuration];
}

- (NSButton *)pickerButton {
  NSButton *button = [NSButton buttonWithTitle:@"" image:[self symbol:@"chevron.down" size:11] target:self action:@selector(press:)];
  button.tag = CONTROL_PICKER;
  button.imagePosition = NSImageTrailing;
  button.lineBreakMode = NSLineBreakByTruncatingTail;
  button.controlSize = NSControlSizeLarge;
  button.font = [NSFont systemFontOfSize:13 weight:NSFontWeightMedium];
  button.refusesFirstResponder = YES;
  button.translatesAutoresizingMaskIntoConstraints = NO;
  if (@available(macOS 26.0, *)) {
    button.bezelStyle = NSBezelStyleGlass;
    button.borderShape = NSControlBorderShapeCapsule;
  }
  return button;
}

- (NSButton *)iconButton:(NSString *)symbol label:(NSString *)label control:(NSInteger)control {
  NSButton *button = [NSButton buttonWithImage:[self symbol:symbol size:15] target:self action:@selector(press:)];
  button.tag = control;
  button.toolTip = label;
  button.accessibilityLabel = label;
  button.refusesFirstResponder = YES;
  // The glass is the button's ground; without glass it keeps the system's bezel.
  if (@available(macOS 26.0, *)) button.bordered = NO;
  [button.widthAnchor constraintEqualToConstant:36].active = YES;
  [button.heightAnchor constraintEqualToConstant:36].active = YES;
  return button;
}

- (NSView *)glassAround:(NSArray<NSButton *> *)buttons {
  NSStackView *row = [NSStackView stackViewWithViews:buttons];
  row.spacing = 0;
  if (buttons.count > 1) row.edgeInsets = NSEdgeInsetsMake(0, 4, 0, 4);
  if (@available(macOS 26.0, *)) {
    NSGlassEffectView *glass = [NSGlassEffectView new];
    glass.cornerRadius = 18;
    glass.contentView = row;
    if (@available(macOS 27.0, *)) glass.effectIsInteractive = YES;
    return glass;
  }
  return row;
}

- (void)press:(NSButton *)button {
  self.pressed(self.context, button.tag);
}

@end

static Controls *controls;

void controls_start(void *view_pointer, double left, double margin, double middle, Pressed pressed, void *context) {
  NSView *view = (__bridge NSView *)view_pointer;
  controls = [Controls new];
  controls.pressed = pressed;
  controls.context = context;
  NSButton *picker = controls.picker = [controls pickerButton];
  [picker setContentCompressionResistancePriority:NSLayoutPriorityDefaultLow forOrientation:NSLayoutConstraintOrientationHorizontal];
  controls.screenshot = [controls iconButton:@"camera.viewfinder" label:@"Save a screenshot to the Desktop" control:CONTROL_SCREENSHOT];
  controls.record = [controls iconButton:@"record.circle" label:@"Record the screen" control:CONTROL_RECORD];
  NSButton *home = [controls iconButton:@"square.grid.3x3.fill" label:@"Home" control:CONTROL_HOME];
  NSButton *rotate = [controls iconButton:@"rectangle.portrait.rotate" label:@"Rotate" control:CONTROL_ROTATE];
  NSStackView *bar = controls.bar = [NSStackView stackViewWithViews:@[
    [controls glassAround:@[ home, controls.screenshot, controls.record ]],
    [controls glassAround:@[ rotate ]],
  ]];
  bar.spacing = 8;
  bar.hidden = YES;
  bar.translatesAutoresizingMaskIntoConstraints = NO;
  [view addSubview:picker];
  [view addSubview:bar];
  [NSLayoutConstraint activateConstraints:@[
    [picker.leadingAnchor constraintGreaterThanOrEqualToAnchor:view.leadingAnchor constant:left],
    [picker.centerYAnchor constraintEqualToAnchor:view.topAnchor constant:middle],
    [picker.trailingAnchor constraintEqualToAnchor:view.trailingAnchor constant:-margin],
    [bar.centerXAnchor constraintEqualToAnchor:view.centerXAnchor],
    [bar.bottomAnchor constraintEqualToAnchor:view.bottomAnchor constant:-margin],
  ]];
}

void controls_update(const char *json) {
  NSDictionary *state = [NSJSONSerialization JSONObjectWithData:[@(json) dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
  BOOL recording = [state[@"recording"] boolValue];
  controls.bar.hidden = ![state[@"live"] boolValue];
  controls.picker.title = state[@"title"];
  controls.picker.accessibilityLabel = [@"Simulator: " stringByAppendingString:state[@"title"]];
  controls.record.image = [controls symbol:recording ? @"stop.circle.fill" : @"record.circle" size:15];
  controls.record.contentTintColor = recording ? NSColor.systemRedColor : nil;
  controls.record.toolTip = controls.record.accessibilityLabel = recording ? @"Stop recording" : @"Record the screen";
}

void controls_saved(bool recording) {
  NSButton *button = recording ? controls.record : controls.screenshot;
  NSImage *usual = [controls symbol:recording ? @"record.circle" : @"camera.viewfinder" size:15];
  button.image = [controls symbol:@"checkmark" size:15];
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1200 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
    if (!recording || !button.contentTintColor) button.image = usual;
  });
}

double controls_picker_left(void) { return NSMinX([controls.picker convertRect:controls.picker.bounds toView:nil]); }
