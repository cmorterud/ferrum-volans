// A pretended DualSense: device usb|bt SECONDS. Presses cross, pushes the left stick, pulls L2, in turn.
#import <Foundation/Foundation.h>
#import <IOKit/hid/IOHIDKeys.h>
#include <mach/mach_time.h>
#include <zlib.h>
#include "desc.h"
typedef struct __IOHIDUserDevice *Dev;
extern Dev IOHIDUserDeviceCreateWithProperties(CFAllocatorRef, CFDictionaryRef, IOOptionBits);
extern void IOHIDUserDeviceRegisterGetReportBlock(Dev, IOReturn (^)(IOHIDReportType, uint32_t, uint8_t *, CFIndex *));
extern void IOHIDUserDeviceRegisterSetReportBlock(Dev, IOReturn (^)(IOHIDReportType, uint32_t, const uint8_t *, CFIndex));
extern void IOHIDUserDeviceSetDispatchQueue(Dev, dispatch_queue_t);
extern void IOHIDUserDeviceSetCancelHandler(Dev, dispatch_block_t);
extern void IOHIDUserDeviceActivate(Dev);
extern IOReturn IOHIDUserDeviceHandleReportWithTimeStamp(Dev, uint64_t, const uint8_t *, CFIndex);
static uint32_t sign(uint8_t seed, const uint8_t *r, size_t n) { return crc32(crc32(0, &seed, 1), r, n); }
int main(int argc, char **argv) {
  @autoreleasepool {
    setbuf(stdout, NULL);
    BOOL bt = argc > 1 && !strcmp(argv[1], "bt");
    int seconds = argc > 2 ? atoi(argv[2]) : 20;
    NSData *desc = bt ? [NSData dataWithBytes:bt_desc length:sizeof bt_desc] : [NSData dataWithBytes:usb_desc length:sizeof usb_desc];
    NSDictionary *props = @{ @kIOHIDReportDescriptorKey : desc, @kIOHIDVendorIDKey : @0x054C, @kIOHIDProductIDKey : @0x0CE6,
      @kIOHIDVersionNumberKey : @0x0100, @kIOHIDProductKey : @"DualSense Wireless Controller", @kIOHIDManufacturerKey : @"Sony Interactive Entertainment",
      @kIOHIDTransportKey : bt ? @"Bluetooth" : @"USB", @kIOHIDSerialNumberKey : @"aa-bb-cc-dd-ee-01", @kIOHIDLocationIDKey : @0x1234567,
      @kIOHIDPrimaryUsagePageKey : @1, @kIOHIDPrimaryUsageKey : @5, @"VendorIDSource" : bt ? @2 : @0 };
    Dev dev = IOHIDUserDeviceCreateWithProperties(NULL, (__bridge CFDictionaryRef)props, 0);
    printf("device %s: %s\n", argv[1], dev ? "made" : "REFUSED");
    if (!dev) return 1;
    __block BOOL full = !bt;
    dispatch_queue_t q = dispatch_queue_create("pad", NULL);
    IOHIDUserDeviceRegisterGetReportBlock(dev, ^IOReturn(IOHIDReportType t, uint32_t id, uint8_t *out, CFIndex *len) {
      printf("device: get report %#x, room %ld\n", id, (long)*len);
      static const uint8_t r5[] = {0x05,0xff,0xff,0xf2,0xff,0x04,0x00,0x9d,0x22,0x5e,0xdd,0x92,0x22,0x52,0xdd,0xba,0x22,0x51,0xdd,0x1c,0x02,0x1c,0x02,0xfb,0x1f,0x05,0xe0,0x83,0x1f,0x99,0xdf,0x07,0x20,0xfc,0xdf,0x05,0x00};
      static const uint8_t r9[] = {0x09,0x01,0xee,0xdd,0xcc,0xbb,0xaa,0x08,0x25,0x00};
      static const uint8_t r20[] = {0x20,0x41,0x75,0x67,0x20,0x31,0x38,0x20,0x32,0x30,0x32,0x30,0x30,0x36,0x3a,0x32,0x30,0x3a,0x32,0x39,0x03,0x00,0x04,0x00,0x13,0x03,0x00,0x00,0x1e,0x00,0x00,0x01,0x41,0x0a,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x04,0x02,0x00,0x00,0x2a,0x00,0x01,0x00,0x06,0x00,0x01,0x00,0x06,0x00,0x00,0x00};
      uint8_t r[64] = {0}; size_t n;
      if (id == 5) { memcpy(r, r5, sizeof r5); n = 41; full = YES; } else if (id == 9) { memcpy(r, r9, sizeof r9); n = 20; }
      else if (id == 0x20) { memcpy(r, r20, sizeof r20); n = 64; } else return kIOReturnUnsupported;
      if (bt) { uint32_t c = sign(0xA3, r, n - 4); memcpy(r + n - 4, &c, 4); }
      if (*len < (CFIndex)n) n = *len;
      memcpy(out, r, n); *len = n; return kIOReturnSuccess;
    });
    IOHIDUserDeviceRegisterSetReportBlock(dev, ^IOReturn(IOHIDReportType t, uint32_t id, const uint8_t *in, CFIndex len) {
      static int told; if (told++ < 5) printf("device: set report %#x, %ld bytes\n", id, (long)len);
      if (bt && id == 0x31) full = YES;
      return kIOReturnSuccess;
    });
    IOHIDUserDeviceSetDispatchQueue(dev, q);
    IOHIDUserDeviceSetCancelHandler(dev, ^{});
    IOHIDUserDeviceActivate(dev);
    for (int i = 0; i < seconds * 100; i++) {
      int phase = (i / 50) % 4;
      uint8_t lx = phase == 1 ? 255 : 128, l2 = phase == 2 ? 255 : 0, b0 = phase == 0 ? 0x28 : 0x08, b1 = phase == 2 ? 0x04 : 0, b2 = phase == 3 ? 0x02 : 0;
      uint8_t r[78] = {0}; size_t n;
      uint8_t common[] = {lx, 128, 128, 128, l2, 0, (uint8_t)i, b0, b1, b2};
      if (!bt) { r[0] = 1; memcpy(r + 1, common, sizeof common); r[33] = r[37] = 0x80; r[53] = 0x18; n = 64; }
      else if (full) { r[0] = 0x31; r[1] = (i & 15) << 4 | 1; memcpy(r + 2, common, sizeof common); r[34] = r[38] = 0x80; r[54] = 0x08; uint32_t c = sign(0xA1, r, 74); memcpy(r + 74, &c, 4); n = 78; }
      else { uint8_t s[] = {1, lx, 128, 128, 128, b0, b1, b2, l2, 0}; memcpy(r, s, sizeof s); n = 10; }
      IOReturn e = IOHIDUserDeviceHandleReportWithTimeStamp(dev, mach_absolute_time(), r, n);
      if (i % 200 == 0) printf("device: %d sent, %s report, %#x\n", i, bt ? (full ? "full 0x31" : "simple 0x01") : "usb", e);
      usleep(10000);
    }
  }
}
