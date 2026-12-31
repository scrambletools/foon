#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>
#include <crt_externs.h>

@interface CGVirtualDisplayDescriptor : NSObject
@property(copy) NSString *name;
@property unsigned int maxPixelsWide, maxPixelsHigh, vendorID, productID, serialNum;
@property CGSize sizeInMillimeters;
@property(strong) dispatch_queue_t queue;
@end
@interface CGVirtualDisplayMode : NSObject
- (instancetype)initWithWidth:(unsigned int)w height:(unsigned int)h refreshRate:(double)r;
@end
@interface CGVirtualDisplaySettings : NSObject
@property(strong) NSArray *modes;
@property unsigned int hiDPI;
@end
@interface CGVirtualDisplay : NSObject
@property(readonly) unsigned int displayID;
- (instancetype)initWithDescriptor:(CGVirtualDisplayDescriptor *)d;
- (BOOL)applySettings:(CGVirtualDisplaySettings *)s;
@end

static void say(CGDirectDisplayID id) {
    CGDisplayModeRef mode = CGDisplayCopyDisplayMode(id);
    CGRect at = CGDisplayBounds(id);
    fprintf(stderr, "display %u at %.0f,%.0f %.0fx%.0f, %zux%zu pixels, main %d\n", id, at.origin.x, at.origin.y,
            at.size.width, at.size.height, CGDisplayModeGetPixelWidth(mode), CGDisplayModeGetPixelHeight(mode),
            CGDisplayIsMain(id));
}

static int display(void) {
    CGVirtualDisplayDescriptor *descriptor = [NSClassFromString(@"CGVirtualDisplayDescriptor") new];
    descriptor.name = @"Screen";
    descriptor.maxPixelsWide = 2560;
    descriptor.maxPixelsHigh = 1600;
    descriptor.sizeInMillimeters = CGSizeMake(286, 179);
    descriptor.vendorID = 0x1234;
    descriptor.productID = 0x5678;
    descriptor.serialNum = 1;
    descriptor.queue = dispatch_get_main_queue();
    static CGVirtualDisplay *made;
    made = [[NSClassFromString(@"CGVirtualDisplay") alloc] initWithDescriptor:descriptor];
    CGVirtualDisplaySettings *settings = [NSClassFromString(@"CGVirtualDisplaySettings") new];
    settings.hiDPI = 1;
    settings.modes = @[ [[NSClassFromString(@"CGVirtualDisplayMode") alloc] initWithWidth:1280 height:800 refreshRate:60] ];
    fprintf(stderr, "applied %d\n", [made applySettings:settings]);
    sleep(2);
    CGDirectDisplayID ids[8];
    uint32_t count = 0;
    CGGetOnlineDisplayList(8, ids, &count);
    CGDisplayConfigRef change;
    CGBeginDisplayConfiguration(&change);
    CGConfigureDisplayOrigin(change, made.displayID, 0, 0);
    for (uint32_t i = 0, x = 1280; i < count; i++) {
        if (ids[i] == made.displayID) continue;
        CGConfigureDisplayOrigin(change, ids[i], x, 0);
        x += CGDisplayBounds(ids[i]).size.width;
    }
    fprintf(stderr, "arranged %d\n", CGCompleteDisplayConfiguration(change, kCGConfigureForSession));
    sleep(2);
    for (uint32_t i = 0; i < count; i++) say(ids[i]);
    [NSRunLoop.mainRunLoop runUntilDate:NSDate.distantFuture];
    return 0;
}

static void mouse(CGEventType type, CGPoint at) {
    CGEventRef event = CGEventCreateMouseEvent(NULL, type, at, kCGMouseButtonLeft);
    CGEventPost(kCGHIDEventTap, event);
    CFRelease(event);
    usleep(120000);
}

int main(int argc, char **argv) {
    @autoreleasepool {
        NSString *what = argc > 1 ? @(argv[1]) : @"";
        if ([what isEqual:@"display"]) return display();
        if ([what isEqual:@"wallpaper"]) {
            NSError *error = nil;
            for (NSScreen *screen in NSScreen.screens)
                [NSWorkspace.sharedWorkspace setDesktopImageURL:[NSURL fileURLWithPath:@(argv[2])] forScreen:screen options:@{} error:&error];
            if (error) NSLog(@"%@", error);
            return error != nil;
        }
        if ([what isEqual:@"paint"]) {
            BOOL dark = !strcmp(argv[3], "dark");
            NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:2560 pixelsHigh:1600 bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
            NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithBitmapImageRep:rep];
            NSColor *a = dark ? [NSColor colorWithSRGBRed:0.02 green:0.20 blue:0.19 alpha:1] : [NSColor colorWithSRGBRed:0.62 green:0.86 blue:0.82 alpha:1];
            NSColor *b = dark ? [NSColor colorWithSRGBRed:0.05 green:0.07 blue:0.10 alpha:1] : [NSColor colorWithSRGBRed:0.90 green:0.95 blue:0.96 alpha:1];
            [[[NSGradient alloc] initWithStartingColor:a endingColor:b] drawInRect:NSMakeRect(0, 0, 2560, 1600) angle:60];
            return ![[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:@(argv[2]) atomically:YES];
        }
        if ([what isEqual:@"click"] || [what isEqual:@"hover"]) {
            CGPoint at = CGPointMake(atof(argv[2]), atof(argv[3]));
            mouse(kCGEventMouseMoved, at);
            if ([what isEqual:@"click"]) {
                mouse(kCGEventLeftMouseDown, at);
                mouse(kCGEventLeftMouseUp, at);
            }
            return 0;
        }
        if ([what isEqual:@"windows"]) {
            NSArray *all = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
            for (NSDictionary *window in all) {
                CGRect at;
                CGRectMakeWithDictionaryRepresentation((CFDictionaryRef)window[@"kCGWindowBounds"], &at);
                printf("%s %s %s %.0f %.0f %.0f %.0f %s\n", [window[@"kCGWindowOwnerPID"] stringValue].UTF8String,
                       [window[@"kCGWindowNumber"] stringValue].UTF8String, [window[@"kCGWindowLayer"] stringValue].UTF8String,
                       at.origin.x, at.origin.y, at.size.width, at.size.height, [window[@"kCGWindowOwnerName"] UTF8String]);
            }
            return 0;
        }
    }
    return 2;
}
