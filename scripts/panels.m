// Opens the panels of several plug-ins in one process, as a host with several of them does. No sound, and nothing comes to the front.
//   panels BUNDLE.component...
// First each Audio Unit's in turn, and all stay open; they are closed; then each alone, from the last to the first, where it draws before its window is
// displayed. Every one must come from its own bundle and be drawn. The first three must also stay while the sample rate changes, and
// are taken out of their window and put back, as some hosts do. auhost.m has one plug-in to a process, so it can't see what two of them share.
#import <AppKit/AppKit.h>
#import <AudioToolbox/AudioToolbox.h>
#import <AudioUnit/AUCocoaUIView.h>
#import <objc/runtime.h>
#include <dlfcn.h>
#define CK(x) do { OSStatus e_ = (x); if (e_) { printf("FAIL %s: %d\n", #x, (int)e_); exit(1); } } while (0)

// it draws behind a locked screen too
@interface TestWindow : NSWindow @end
@implementation TestWindow
- (NSRect)constrainFrameRect:(NSRect)r toScreen:(NSScreen *)s { return r; }
- (NSWindowOcclusionState)occlusionState { return NSWindowOcclusionStateVisible; }
@end

@interface Panel : NSObject { @public NSString *name; NSBundle *bundle; AudioComponent comp; AudioUnit au; NSView *view; TestWindow *win; } @end
@implementation Panel @end

static int bad;
static void fail(Panel *p, const char *why) { printf("FAIL %s: %s\n", p->name.UTF8String, why); bad = 1; }
static void look(double s) { [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:s]]; }
static OSType four(NSString *s) { const char *c = s.UTF8String; return c[0] << 24 | c[1] << 16 | c[2] << 8 | c[3]; }

static TestWindow *window(NSSize s) {
  TestWindow *w = [[TestWindow alloc] initWithContentRect:NSMakeRect(60, 100, s.width, s.height) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
  w.releasedWhenClosed = NO; w.level = CGWindowLevelForKey(kCGMinimumWindowLevelKey) + 1; return w;
}
// `early`: the panel's own timer comes before the window's first display, as a slow or busy Mac has it now and then. What it drew then was once lost, and its place stayed
// empty (F-2078).
static void show(Panel *p, int early) { @autoreleasepool {
  CK(AudioComponentInstanceNew(p->comp, &p->au)); CK(AudioUnitInitialize(p->au));
  UInt32 z; Boolean w; CK(AudioUnitGetPropertyInfo(p->au, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global, 0, &z, &w));
  AudioUnitCocoaViewInfo *i = malloc(z); CK(AudioUnitGetProperty(p->au, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global, 0, i, &z));
  NSURL *at = CFBridgingRelease(i->mCocoaAUViewBundleLocation); NSString *class = CFBridgingRelease(i->mCocoaAUViewClass[0]); free(i);
  if (![at.URLByStandardizingPath.path isEqual:p->bundle.bundleURL.URLByStandardizingPath.path]) return fail(p, "it says its panel is in another bundle");
  // MainStage asks the bundle for the class, and gets none if another bundle's class has that name; NSClassFromString would give that other one
  Class k = [[NSBundle bundleWithURL:at] classNamed:class]; if (!k) return fail(p, "no class for its panel in its bundle");
  p->view = [(id<AUCocoaUIBase>)[[k alloc] init] uiViewForAudioUnit:p->au withSize:NSZeroSize]; if (!p->view) return fail(p, "no panel");
  if (![@(class_getImageName(p->view.class)).stringByResolvingSymlinksInPath hasPrefix:p->bundle.bundlePath.stringByResolvingSymlinksInPath]) fail(p, "another bundle's panel");
  NSSize s = p->view.frame.size;
  p->win = window(s);
  [p->win.contentView addSubview:p->view]; [p->view setFrameOrigin:NSZeroPoint];
  if (early) CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0, true);
  [p->win orderFrontRegardless];
} }

// A panel has hundreds of colours; a view that nobody draws in has one.
static int colours(Panel *p) { @autoreleasepool {
  static CGImageRef (*cap)(CGRect, uint32_t, uint32_t, uint32_t); if (!cap) cap = dlsym(RTLD_DEFAULT, "CGWindowListCreateImage");
  CGImageRef g = cap(CGRectNull, 1 << 3, (uint32_t)p->win.windowNumber, 1); if (!g) return 0;
  NSBitmapImageRep *r = [[NSBitmapImageRep alloc] initWithCGImage:g]; CGImageRelease(g);
  NSMutableSet *seen = [NSMutableSet set]; NSUInteger v[5];
  for (long y = 0; y < r.pixelsHigh; y += 7) for (long x = 0; x < r.pixelsWide; x += 7) { [r getPixel:v atX:x y:y]; [seen addObject:@(v[0] << 16 | v[1] << 8 | v[2])]; }
  return (int)seen.count;
} }
static void drawn(Panel *p) {
  if (!p->view) return;
  int n = 0; for (int i = 0; i < 40 && n < 100; i++) { look(.1); n = colours(p); }
  NSSize s = p->view.frame.size; char t[99]; snprintf(t, sizeof t, "its panel is %.0f x %.0f with %d colours", s.width, s.height, n);
  if (n < 100 || s.width < 300 || s.height < 200) fail(p, t);
}
// The mouse leaves during a drag at the corner, and the button comes up with no movement between: the panel takes its new size all the same. The view is
// told of it directly, so the Mac's own mouse has no part in it.
static void lets_go(Panel *p) { @autoreleasepool {
  NSView *v = p->view;
  while (v && [v.class instanceMethodForSelector:@selector(mouseExited:)] == [NSView instanceMethodForSelector:@selector(mouseExited:)]) v = v.subviews.firstObject;
  if (!v) return fail(p, "no view that takes the mouse");
  NSSize s = v.bounds.size, was = p->view.frame.size;
  NSEvent *(^at)(NSEventType, double) = ^(NSEventType t, double in) {
    NSPoint q = [v convertPoint:NSMakePoint(s.width - 6 - in, s.height - 6 - in * s.height / s.width) toView:nil];
    return [NSEvent mouseEventWithType:t location:q modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:p->win.windowNumber context:nil eventNumber:0 clickCount:1 pressure:1];
  };
  [v mouseMoved:at(NSEventTypeMouseMoved, 0)]; look(.3);
  [v mouseDown:at(NSEventTypeLeftMouseDown, 0)]; look(.3);
  [v mouseDragged:at(NSEventTypeLeftMouseDragged, s.width / 8)]; look(.3);
  [v mouseExited:at(NSEventTypeLeftMouseDragged, s.width / 8)]; look(.3);
  [v mouseUp:at(NSEventTypeLeftMouseUp, s.width / 8)];
  for (int i = 0; i < 30 && p->view.frame.size.width >= was.width; i++) look(.1);
  if (p->view.frame.size.width >= was.width) fail(p, "its corner is still held after the mouse left and the button came up");
} }
static void hide(Panel *p) { @autoreleasepool {
  [p->view removeFromSuperview]; p->view = nil; [p->win orderOut:nil]; p->win = nil; look(.02);
  if (p->au) { AudioUnitUninitialize(p->au); AudioComponentInstanceDispose(p->au); p->au = 0; }
} }
static NSView *editor(NSView *v) {
  if ([v isKindOfClass:NSClassFromString(@"NSOpenGLView")]) return v;
  for (NSView *i in v.subviews) { NSView *e = editor(i); if (e) return e; }
  return nil;
}
// A host uninitialises a unit to change its sample rate or its blocks. The panel stays as it is meanwhile, and afterwards (F-2079).
static void rates(Panel *p) { @autoreleasepool {
  NSView *e = editor(p->view); CK(AudioUnitUninitialize(p->au)); drawn(p);
  for (int scope = kAudioUnitScope_Input; scope <= kAudioUnitScope_Output; scope++) {   // a synth has no input
    AudioStreamBasicDescription f; UInt32 z = sizeof f; if (AudioUnitGetProperty(p->au, kAudioUnitProperty_StreamFormat, scope, 0, &f, &z)) continue;
    f.mSampleRate = 96000; CK(AudioUnitSetProperty(p->au, kAudioUnitProperty_StreamFormat, scope, 0, &f, sizeof f));
  }
  UInt32 most = 2048; CK(AudioUnitSetProperty(p->au, kAudioUnitProperty_MaximumFramesPerSlice, kAudioUnitScope_Global, 0, &most, sizeof most));
  CK(AudioUnitInitialize(p->au)); drawn(p);
  if (e && editor(p->view) != e) fail(p, "another sample rate closed its editor");
} }
// Out of its window the editor closes, and back in one it must be made again, at once or later, in the same window or another (F-2079). A view that only changes windows
// keeps the editor it has. One that comes back after its Audio Unit has gone stays empty and does no harm,
// whether it was in a window then or, with `out`, not.
static void back(Panel *p, BOOL out) { @autoreleasepool {
  NSView *v = p->view; TestWindow *home = p->win, *other = window(v.frame.size); [other orderFrontRegardless];
  for (int i = 0; i < 3; i++) {
    [v removeFromSuperview]; if (editor(v)) fail(p, "out of its window the editor stays");
    if (i == 1) look(.2);
    p->win = i == 2 ? other : home; [p->win.contentView addSubview:v]; drawn(p);
  }
  NSView *e = editor(v); p->win = home; [home.contentView addSubview:v]; drawn(p);
  if (e && editor(v) != e) fail(p, "a move to another window made a second editor");
  e = nil; if (out) [v removeFromSuperview];
  AudioUnitUninitialize(p->au); AudioComponentInstanceDispose(p->au); p->au = 0; if (editor(v)) fail(p, "its editor outlives its Audio Unit");
  [v removeFromSuperview]; [home.contentView addSubview:v]; look(.1); if (editor(v)) fail(p, "an editor without an Audio Unit");
  [other orderOut:nil];
} }

int main(int argc, char **argv) { @autoreleasepool {
  setvbuf(stdout, 0, _IOLBF, 0);
  [NSApplication sharedApplication]; [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory]; [NSApp finishLaunching];
  NSMutableArray<Panel *> *all = [NSMutableArray array];
  for (int a = 1; a < argc; a++) {
    NSBundle *b = [NSBundle bundleWithPath:@(argv[a]).stringByStandardizingPath]; void *lib = b ? dlopen(b.executablePath.UTF8String, RTLD_NOW) : 0;
    if (!lib) { printf("FAIL %s: %s\n", argv[a], b ? dlerror() : "no bundle"); return 1; }
    for (NSDictionary *u in b.infoDictionary[@"AudioComponents"]) {
      Panel *p = [Panel new]; p->bundle = b; p->name = u[@"name"];
      // for this process only, and by a maker's code of its own: what is installed on this Mac has no part in it
      AudioComponentDescription d = {four(u[@"type"]), four(u[@"subtype"]), 'Dptt', 0, 0};
      AudioComponentFactoryFunction f = (AudioComponentFactoryFunction)dlsym(lib, [u[@"factoryFunction"] UTF8String]);
      p->comp = f ? AudioComponentRegister(&d, (__bridge CFStringRef)p->name, 1, f) : 0;
      if (!p->comp) { fail(p, "not registered"); continue; }
      [all addObject:p];
    }
  }
  for (Panel *p in all) show(p, 0);
  for (Panel *p in all) drawn(p);
  if (all.count) lets_go(all[0]);
  for (Panel *p in all) hide(p);
  for (Panel *p in all.reverseObjectEnumerator) { show(p, 1); drawn(p); hide(p); }
  for (int i = 0; i < 3 && i < all.count; i++) { Panel *p = all[i]; show(p, 0); drawn(p); if (p->view) { rates(p); back(p, i % 2); } hide(p); }
  if (!bad) printf("ok   %d panels in one process, open together and one after the other\n", (int)all.count);
  return bad;
} }
