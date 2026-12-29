// What IOHIDManager's elements say (as gilrs reads them), and what GameController says.
#import <AppKit/AppKit.h>
#import <GameController/GameController.h>
#import <IOKit/hid/IOHIDManager.h>
static int elements;
static void on_value(void *c, IOReturn r, void *s, IOHIDValueRef v) {
  IOHIDElementRef e = IOHIDValueGetElement(v);
  uint32_t page = IOHIDElementGetUsagePage(e), usage = IOHIDElementGetUsage(e);
  if (page != 1 && page != 9) return;
  if (elements++ < 12) printf("  iohid: page %u usage %#x = %ld\n", page, usage, (long)IOHIDValueGetIntegerValue(v));
}
static void on_match(void *c, IOReturn r, void *s, IOHIDDeviceRef d) {
  NSLog(@"iohid sees %@, version %@, location %@, transport %@", IOHIDDeviceGetProperty(d, CFSTR(kIOHIDProductKey)), IOHIDDeviceGetProperty(d, CFSTR(kIOHIDVersionNumberKey)), IOHIDDeviceGetProperty(d, CFSTR(kIOHIDLocationIDKey)), IOHIDDeviceGetProperty(d, CFSTR(kIOHIDTransportKey)));
}
int main(int argc, char **argv) {
  @autoreleasepool {
    setbuf(stdout, NULL);
    [NSApplication sharedApplication];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
    GCController.shouldMonitorBackgroundEvents = !(argc > 2);
    IOHIDManagerRef m = IOHIDManagerCreate(NULL, 0);
    IOHIDManagerSetDeviceMatching(m, (__bridge CFDictionaryRef)@{ @kIOHIDDeviceUsagePageKey : @1, @kIOHIDDeviceUsageKey : @5 });
    IOHIDManagerRegisterDeviceMatchingCallback(m, on_match, NULL);
    IOHIDManagerRegisterInputValueCallback(m, on_value, NULL);
    IOHIDManagerScheduleWithRunLoop(m, CFRunLoopGetMain(), kCFRunLoopDefaultMode);
    printf("iohid open: %#x\n", IOHIDManagerOpen(m, 0));
    __block int ticks = 0, last = -1; __block NSString *before = @"";
    [NSTimer scheduledTimerWithTimeInterval:0.05 repeats:YES block:^(NSTimer *t) {
      NSMutableString *now = [NSMutableString new];
      for (GCController *g in GCController.controllers) {
        GCExtendedGamepad *p = g.extendedGamepad;
        [now appendFormat:@"%@ / %@ / %@ cross %d stick %.2f L2 %.2f touchpad %d", g.vendorName, g.productCategory, p.class, p.buttonA.pressed, p.leftThumbstick.xAxis.value, p.leftTrigger.value, [p isKindOfClass:GCDualSenseGamepad.class] && ((GCDualSenseGamepad *)p).touchpadButton.pressed];
      }
      if (![now isEqual:before]) { printf("  gc: %s\n", now.UTF8String); before = now; }
      if (++ticks % 40 == 0 && elements != last) { printf("iohid values so far: %d\n", elements); last = elements; }
      if (ticks > 20 * atoi(argv[1])) { printf("iohid values in all: %d\n", elements); exit(0); }
    }];
    [NSApp run];
  }
}
