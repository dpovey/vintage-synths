// A small offline host for the synths here: no install, no sound, no Logic.
//   auhost DYLIB SUBTYPE [actions...]   actions run in order on one instance at 48 kHz, stereo, blocks of 256.
//   SUBTYPE is Po82 for a synth, aufx:Ch82 for an effect (stereo in) and aufx1:Ch82 for one on a mono track (stereo out),
//   or aufx11:Ch82 (mono out). aumf: in place of aufx: is an effect that is played from the keys. A + before the colon (aufx+:Ti77)
//   connects the side chain, stereo; @1 at the end (aufx+:Ti77@1) takes the second Audio Unit in the bundle.
//     tone HZ LEVEL      what goes into an effect from here on: this sine
//     feed FILE.wav      or this file (16-bit, stereo as `wav` writes or mono), from its start, then silence
//     side FILE.wav      the same into the side chain
//     info               parameters, latency and an effect's tail, and how often the host has been told of another of either, and the time
//     ids                the parameters' numbers, in the order a host gets them
//     hear N             from here on measure and record this output instead of the main one, 0; the others are rendered too
//     set NAME=VALUE     set a parameter (the host's own scale)
//     get NAME           print a parameter
//     touches            print how often a control was taken hold of and let go, as the host is told; only from the first `touches` on
//     midi S D1 D2       send a MIDI message (hex) before the next block
//     tempo BPM | play BEAT | stop    the host's tempo; play its song from this beat; stop it
//     offline 1 | offline 0    say that it renders ahead of time from here on, as Logic does around a bounce; or live again
//     idle               uninitialise it, as a host does to change the rate; its parameters and its editor go on without sound
//     rate HZ N          initialise it again at this sample rate, for blocks of up to N
//     run SECONDS        render; prints peak, RMS, the render's CPU share, and the shortest and longest gap between
//                        rising zero crossings as pitches; for an effect also how far the output is from the input
//     cost SECONDS       render without keeping it, and print the millions of instructions, and of cycles, and the milliseconds that a second of sound took
//     wait SECONDS       render nothing, and let the plug-in say what it has to say
//     live SECONDS       the same as run in real time, so another process can play the synth meanwhile; SIGTERM ends it early
//     wav FILE           write everything rendered so far (16-bit stereo)
//     raw FILE           the same as it came, 32-bit floats without a header
//     open               open the editor window, behind the desktop picture
//     reopen N X Y       open and close the editor N times, more than 8, in each of the ways a host does, once with what a click at X Y opens still open;
//                        prints how many OpenGL views and contexts are left, and by how much memory grew after the first eight times
//     shot FILE.png      photograph the editor, without the window's title bar
//     film DIR SECONDS   render, and photograph it 30 times a second of what is rendered; its lights go by that time too, from here on. More of
//                        these go on counting. The keys glow only with VINTAGE_SYNTHS_GLOW=1; without that this Mac's own setting has no say
//     click X Y | rclick X Y | drag X Y DY    mouse in the editor, points from the top left
//     twice X Y          a double click
//     pull X Y DX DY     a drag in any direction; `hold X Y DX DY` leaves the button down and `drop` lets it go
//     rest X Y | away    move the mouse there and leave it for longer than a label waits; or out of the window
//     force STAGE P      while it is down: a trackpad's pressure, 0 to 1 within a click (stage 1) or a deep one (2)
//     onto FILE          drag this file onto the editor and let it go there; says whether the editor took it
//     type TEXT          type it on the computer's keyboard, into what was clicked last
//     ctl JSON           send a line to the synth's own control socket, as scripts/synth does; prints the answer
//     ctlbad JSON        the same for a request that must be refused
//     state              save the state, change every parameter in a new instance, restore it there, compare; then damaged copies
//     save FILE | load FILE    the state as an .aupreset, which another version of the synth can load
// Build: scripts/check.sh does it.
#import <AppKit/AppKit.h>
#import <objc/runtime.h>
#import <AudioToolbox/AudioToolbox.h>
#import <AudioUnit/AUCocoaUIView.h>
#include <dlfcn.h>
#include <glob.h>
#include <libproc.h>
#include <mach/mach.h>
#include <malloc/malloc.h>
#include <pthread/introspection.h>
#include <signal.h>
#include <stdatomic.h>
#include <sys/socket.h>
#include <sys/un.h>
#define CK(x) do { OSStatus e_ = (x); if (e_) { fprintf(stderr, "%s: %d\n", #x, (int)e_); exit(1); } } while (0)
#define BLOCK 256
#define MOST 1024 // parameters
static AudioUnit au; static AudioComponent comp; static double SR = 48000; static BOOL idle;   // uninitialised, so it can't render
static double tempo = 120, beat; static BOOL playing;
static NSMutableData *rec; static Float64 pos; static NSWindow *win; static NSView *view;

// Says it is visible even behind a locked screen, where the editor would otherwise stop drawing and reading the mouse.
// a drawer that opens shrinks its panel on a small screen, and the positions given here are those of the full size
@implementation NSScreen (Large) - (NSRect)visibleFrame { return NSMakeRect(0, 0, 8000, 6000); } @end
@interface TestWindow : NSWindow @end
// The editor asks its window whether it can be seen as each of its passes begins: that tells how many there have been.
static void *plugin; static long passes;
@implementation TestWindow
- (NSRect)constrainFrameRect:(NSRect)r toScreen:(NSScreen *)s { return r; }
- (NSWindowOcclusionState)occlusionState {
  Dl_info by; if (dladdr(__builtin_return_address(0), &by) && by.dli_fbase == plugin) passes++;
  return NSWindowOcclusionStateVisible;
}
@end

static int latencies, tails; static double told_tail; static BOOL rendering;
static void newLatency(void *u, AudioUnit a, AudioUnitPropertyID p, AudioUnitScope s, AudioUnitElement e) { latencies++; }
static void newTail(void *u, AudioUnit a, AudioUnitPropertyID p, AudioUnitScope s, AudioUnitElement e) {
  if (rendering || !pthread_main_np()) { puts("FAIL told of another tail from inside a render"); exit(1); }
  UInt32 z = sizeof told_tail; CK(AudioUnitGetProperty(a, p, kAudioUnitScope_Global, 0, &told_tail, &z)); tails++;
}

// what an effect hears
typedef struct { NSData *data; long at; } Sound;
static UInt32 heard_bus, buses = 1; static BOOL effect, chained; static int ins = 2, outs = 2; static double hz, level; static Sound file, side; static float heard[2][BLOCK], beside[2][BLOCK];
static OSStatus input(void *x, AudioUnitRenderActionFlags *f, const AudioTimeStamp *t, UInt32 bus, UInt32 n, AudioBufferList *b) {
  for (UInt32 c = 0; c < b->mNumberBuffers; c++) memcpy(b->mBuffers[c].mData, (bus ? beside : heard)[c], n * 4);
  return noErr;
}
static float next(Sound *s, int c) {   // the 44 bytes before the samples say how many channels there are
  long z = s->data.length; if (z <= 44) return 0;
  const int16_t *w = (const int16_t *)((const char *)s->data.bytes + 44); int k = ((const int16_t *)s->data.bytes)[11];
  return s->at < (z - 44) / (2 * k) ? w[k * s->at + (k > 1 ? c : 0)] / 32768.0 : 0;
}
static void prepare(void) {
  for (int i = 0; i < BLOCK; i++, file.at++, side.at++) {
    double s = level * sin(2 * M_PI * fmod(hz * (pos + i) / SR, 1));
    for (int c = 0; c < 2; c++) { heard[c][i] = s + next(&file, c); beside[c][i] = next(&side, c); }
  }
}
static Sound sound(const char *path) {
  Sound s = {[NSData dataWithContentsOfFile:@(path)], 0};
  const int16_t *w = s.data.bytes; if (s.data.length < 44 || (w[11] != 1 && w[11] != 2) || w[17] != 16) { fprintf(stderr, "no 16-bit wav file %s\n", path); exit(1); }
  return s;
}
static OSStatus beats(void *x, Float64 *b, Float64 *t) { if (b) *b = beat; if (t) *t = tempo; return noErr; }
static OSStatus state2(void *x, Boolean *p, Boolean *r, Boolean *c, Float64 *s, Boolean *l, Float64 *a, Float64 *b) {
  if (p) *p = playing; if (r) *r = 0; if (c) *c = 0; if (s) *s = pos; if (l) *l = 0; if (a) *a = 0; if (b) *b = 0; return noErr;
}
// Ready to render at this rate, in blocks of up to `most`.
static void start(AudioUnit u, UInt32 most) {
  AudioStreamBasicDescription f = {SR, kAudioFormatLinearPCM, kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved, 4, 1, 4, outs, 32, 0};
  CK(AudioUnitSetProperty(u, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output, 0, &f, sizeof f));
  UInt32 bz = sizeof buses; CK(AudioUnitGetProperty(u, kAudioUnitProperty_ElementCount, kAudioUnitScope_Output, 0, &buses, &bz));
  AudioStreamBasicDescription two = f; two.mChannelsPerFrame = 2;
  for (UInt32 i = 1; i < buses; i++) CK(AudioUnitSetProperty(u, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output, i, &two, sizeof two));
  if (effect) {
    f.mChannelsPerFrame = ins; AURenderCallbackStruct in = {input, 0};
    CK(AudioUnitSetProperty(u, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0, &f, sizeof f));
    CK(AudioUnitSetProperty(u, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input, 0, &in, sizeof in));
    if (chained) {
      f.mChannelsPerFrame = 2;
      CK(AudioUnitSetProperty(u, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 1, &f, sizeof f));
      CK(AudioUnitSetProperty(u, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input, 1, &in, sizeof in));
    }
  }
  CK(AudioUnitSetProperty(u, kAudioUnitProperty_MaximumFramesPerSlice, kAudioUnitScope_Global, 0, &most, sizeof most));
  CK(AudioUnitInitialize(u));
}
static AudioUnit make(void) {
  AudioUnit u; CK(AudioComponentInstanceNew(comp, &u));
  HostCallbackInfo k = {.beatAndTempoProc = beats, .transportStateProc2 = state2};
  CK(AudioUnitSetProperty(u, kAudioUnitProperty_HostCallbacks, kAudioUnitScope_Global, 0, &k, sizeof k));
  start(u, BLOCK); return u;
}
static UInt32 ids(AudioUnit u, AudioUnitParameterID *o) {
  UInt32 z = MOST * sizeof *o; CK(AudioUnitGetProperty(u, kAudioUnitProperty_ParameterList, kAudioUnitScope_Global, 0, o, &z)); return z / sizeof *o;
}
static AudioUnitParameterInfo pinfo(AudioUnit u, AudioUnitParameterID i) {
  AudioUnitParameterInfo n; UInt32 z = sizeof n; CK(AudioUnitGetProperty(u, kAudioUnitProperty_ParameterInfo, kAudioUnitScope_Global, i, &n, &z)); return n;
}
static AudioUnitParameterID find(NSString *name) {
  AudioUnitParameterID a[MOST]; UInt32 n = ids(au, a);
  for (UInt32 i = 0; i < n; i++) if ([(__bridge NSString *)pinfo(au, a[i]).cfNameString isEqual:name]) return a[i];
  fprintf(stderr, "no parameter %s\n", name.UTF8String); exit(1);
}
static float val(AudioUnit u, AudioUnitParameterID i) { float v; CK(AudioUnitGetParameter(u, i, kAudioUnitScope_Global, 0, &v)); return v; }
// The computer's own mouse, which would move the pointer away from where a test has put it. The tests' events don't come this way.
static const NSEventMask hands = NSEventMaskMouseMoved | NSEventMaskMouseEntered | NSEventMaskMouseExited | NSEventMaskCursorUpdate | NSEventMaskScrollWheel | NSEventMaskPressure
  | NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp | NSEventMaskLeftMouseDragged | NSEventMaskRightMouseDown | NSEventMaskRightMouseUp | NSEventMaskRightMouseDragged;
static void pump(double s) {
  NSDate *t = [NSDate dateWithTimeIntervalSinceNow:s];
  while (t.timeIntervalSinceNow > 0) @autoreleasepool {
    NSEvent *e = [NSApp nextEventMatchingMask:NSEventMaskAny untilDate:[NSDate dateWithTimeIntervalSinceNow:.005] inMode:NSDefaultRunLoopMode dequeue:YES];
    if (e && !(NSEventMaskFromType(e.type) & hands)) [NSApp sendEvent:e];
  }
}
// Waits for what has to happen, however busy the computer is, and gives up only when it surely never will.
static void until(const char *what, BOOL (^happened)(void)) {
  NSDate *t = [NSDate dateWithTimeIntervalSinceNow:120];
  while (!happened()) { if (t.timeIntervalSinceNow < 0) { fprintf(stderr, "waited 120 s for %s\n", what); exit(1); } pump(.005); }
}
// The editor reads the mouse and the keyboard at the start of a pass, so what was sent before it counts from then on.
static void look(int n) { long to = passes + n; until("the editor", ^{ return (BOOL)(passes >= to); }); }
// A synth reads a sound file on a thread of this name, whether it can use it or not, and its editor takes what came of it in a pass after that.
static atomic_long filesRead; static pthread_introspection_hook_t otherHook;
static void thread(unsigned event, pthread_t t, void *at, size_t size) {
  char name[64] = "";
  if (event == PTHREAD_INTROSPECTION_THREAD_TERMINATE && !pthread_getname_np(t, name, sizeof name) && !strcmp(name, "sample")) filesRead++;
  if (otherHook) otherHook(event, t, at, size);
}
static void block(AudioUnit u, float *l, float *r) {
  if (idle) { memset(l, 0, BLOCK * 4); memset(r, 0, BLOCK * 4); return; }
  prepare();
  struct { UInt32 n; AudioBuffer b[2]; } a = {outs, {{1, BLOCK * 4, l}, {1, BLOCK * 4, r}}};
  AudioTimeStamp t = {0}; t.mFlags = kAudioTimeStampSampleTimeValid; t.mSampleTime = pos; pos += BLOCK;
  AudioUnitRenderActionFlags f = 0; rendering = YES; CK(AudioUnitRender(u, &f, &t, 0, BLOCK, (AudioBufferList *)&a)); rendering = NO;
  if (outs == 1) memcpy(r, l, BLOCK * 4);
  for (UInt32 i = 1; i < buses; i++) {   // as a host does that has them connected: the same time again, on each
    static float x[2][BLOCK]; struct { UInt32 n; AudioBuffer b[2]; } o = {2, {{1, BLOCK * 4, x[0]}, {1, BLOCK * 4, x[1]}}};
    f = 0; CK(AudioUnitRender(u, &f, &t, i, BLOCK, (AudioBufferList *)&o));
    if (i == heard_bus) { memcpy(l, x[0], BLOCK * 4); memcpy(r, x[1], BLOCK * 4); }
  }
  if (playing) beat += tempo / 60 * BLOCK / SR;
}
static volatile sig_atomic_t enough;
static void end(int s) { enough = 1; }
static void run(double s, BOOL live) {
  if (live) signal(SIGTERM, end);
  float l[BLOCK], r[BLOCK]; double pk = 0, sq = 0, diff = 0, moved = 0; long n = 0;
  double was = -1, lo = 1e9, hi = 0; float prev = 0; long at = 0;
  clock_t c = clock();
  for (; n < s * SR && !(live && enough); n += BLOCK) {
    block(au, l, r); if (live) usleep(1e6 * BLOCK / SR);
    for (int i = 0; i < BLOCK; i++) { pk = fmax(pk, fabs(l[i])); sq += l[i] * l[i]; diff = fmax(diff, fabs(l[i] - r[i])); moved = fmax(moved, fmax(fabs(l[i] - heard[0][i]), fabs(r[i] - heard[ins - 1][i])));
      if (prev < 0 && l[i] >= 0) { double t = at + prev / (prev - l[i]); if (was >= 0) { double hz = SR / (t - was); lo = fmin(lo, hz); hi = fmax(hi, hz); } was = t; }
      prev = l[i]; at++; }
    for (int i = 0; i < BLOCK; i++) { [rec appendBytes:l + i length:4]; [rec appendBytes:r + i length:4]; }
  }
  double cpu = (double)(clock() - c) / CLOCKS_PER_SEC / (n / SR);
  printf("run %.2f s: peak %.4f rms %.4f L-R %.4f cpu %.2f%% pitch %.1f to %.1f Hz", n / SR, pk, sqrt(sq / n), diff, cpu * 100, hi ? lo : 0, hi);
  if (effect) printf(" changed %.7f", moved);
  printf("\n");
}
static void cost(double s) {
  struct rusage_info_v4 a, b; float l[BLOCK], r[BLOCK]; long n = 0;
  proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&a);
  uint64_t t = clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID);
  for (; n < s * SR; n += BLOCK) block(au, l, r);
  t = clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) - t;
  proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&b);
  printf("cost %.2f %.2f %.3f\n", (b.ri_instructions - a.ri_instructions) / 1e6 / (n / SR), (b.ri_cycles - a.ri_cycles) / 1e6 / (n / SR), t / 1e6 / (n / SR));
}
static void wav(NSString *path) {
  const float *x = rec.bytes; uint32_t n = (uint32_t)(rec.length / 4), sr = SR, z = n * 2, a = 36 + z, sixteen = 16, br = sr * 4;
  uint16_t one = 1, two = 2, four = 4, bits = 16; NSMutableData *d = [NSMutableData data];
  [d appendBytes:"RIFF" length:4]; [d appendBytes:&a length:4]; [d appendBytes:"WAVEfmt " length:8]; [d appendBytes:&sixteen length:4];
  [d appendBytes:&one length:2]; [d appendBytes:&two length:2]; [d appendBytes:&sr length:4]; [d appendBytes:&br length:4];
  [d appendBytes:&four length:2]; [d appendBytes:&bits length:2]; [d appendBytes:"data" length:4]; [d appendBytes:&z length:4];
  for (uint32_t i = 0; i < n; i++) { int16_t s = (int16_t)lrintf(fmaxf(-1, fminf(1, x[i])) * 32767); [d appendBytes:&s length:2]; }
  [d writeToFile:path atomically:YES]; printf("wrote %s\n", path.UTF8String);
}
static void opened(void) {
  UInt32 z; Boolean w; CK(AudioUnitGetPropertyInfo(au, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global, 0, &z, &w));
  AudioUnitCocoaViewInfo *i = malloc(z); CK(AudioUnitGetProperty(au, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global, 0, i, &z));
  NSString *c = (__bridge NSString *)i->mCocoaAUViewClass[0]; Class k = NSClassFromString(c);   // hosts ask the bundle, which panels.m does
  if (!k) k = [[NSBundle bundleWithURL:(__bridge NSURL *)i->mCocoaAUViewBundleLocation] classNamed:c];
  view = [(id<AUCocoaUIBase>)[[k alloc] init] uiViewForAudioUnit:au withSize:NSZeroSize];
  if (!view) { fprintf(stderr, "no view\n"); exit(1); }
  win = [[TestWindow alloc] initWithContentRect:NSMakeRect(60, 100, view.frame.size.width, view.frame.size.height) styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO]; win.releasedWhenClosed = NO;
  // behind the desktop picture: nobody sees it or clicks on it, and it draws and is photographed there as anywhere else
  win.level = CGWindowLevelForKey(kCGMinimumWindowLevelKey) + 1; [win.contentView addSubview:view]; [view setFrameOrigin:NSZeroPoint]; [win orderFrontRegardless];
}
static void open_editor(void) { opened(); look(4); printf("editor %.0f x %.0f\n", view.frame.size.width, view.frame.size.height); }
// the window follows the editor, whose corner was dragged or which asked for more room
static void fit(void) { if (!NSEqualSizes(view.frame.size, win.contentView.frame.size)) { [win setContentSize:view.frame.size]; [view setFrameOrigin:NSZeroPoint]; } }
static NSView *under(double x, double y) { fit(); return [win.contentView hitTest:NSMakePoint(x, view.frame.size.height - y)]; }
static void photograph(NSString *path) {
  static CGImageRef (*cap)(CGRect, uint32_t, uint32_t, uint32_t); if (!cap) cap = dlsym(RTLD_DEFAULT, "CGWindowListCreateImage");
  CGImageRef g = cap(CGRectNull, 1 << 3, (uint32_t)win.windowNumber, 1); if (!g) { fprintf(stderr, "no capture\n"); exit(1); }
  // without the window's title bar: only the editor, which is at the bottom
  size_t w = CGImageGetWidth(g), h = view.frame.size.height * win.backingScaleFactor;
  CGImageRef k = CGImageCreateWithImageInRect(g, CGRectMake(0, CGImageGetHeight(g) - h, w, h));
  [[[[NSBitmapImageRep alloc] initWithCGImage:k] representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:path atomically:YES];
  CGImageRelease(g); CGImageRelease(k);
}
static void film(NSString *dir, double s) {
  static long frames; static double from = -1; float l[BLOCK], r[BLOCK]; if (from < 0) from = pos;
  for (double end = pos + s * SR; pos < end;) @autoreleasepool {
    block(au, l, r); if ((pos - from) * 30 < frames * SR) continue;
    char t[32]; snprintf(t, sizeof t, "%.6f", pos / SR); setenv("VINTAGE_SYNTHS_CLOCK", t, 1);
    look(3); photograph([dir stringByAppendingFormat:@"/%05ld.png", frames++]);
  }
}
static void shot(NSString *path) {
  fit();
  // paints a few more frames while audio runs, so held notes show
  float l[BLOCK], r[BLOCK]; for (int i = 0; i < 20; i++) { block(au, l, r); look(2); }
  photograph(path);
  printf("shot %s %.0fx%.0f\n", path.UTF8String, view.frame.size.width * win.backingScaleFactor, view.frame.size.height * win.backingScaleFactor);
}
static NSEvent *event(NSEventType t, double x, double y) {
  return [NSEvent mouseEventWithType:t location:NSMakePoint(x, view.frame.size.height - y) modifierFlags:0
    timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:win.windowNumber context:nil eventNumber:0 clickCount:1 pressure:1];
}
// what a trackpad that feels how hard it is pressed sends while a button is down. There is no public way to make one that can be posted, so this only
// stands where the application keeps the last event it had
@interface Pressure : NSEvent { @public NSInteger st; float pr; }
@end
@implementation Pressure
- (NSEventType)type { return NSEventTypePressure; }
- (NSInteger)stage { return st; }
- (float)pressure { return pr; }
@end
static Pressure *pressed;
static NSEvent *current(id app, SEL s) { return pressed; }
static NSView *held; static double heldX, heldY;
static int taken, let_go;
static void touched(void *x, void *o, const AudioUnitEvent *e, UInt64 t, Float32 v) { if (e->mEventType == kAudioUnitEvent_BeginParameterChangeGesture) taken++; else let_go++; }
static void touches(void) {
  static AUEventListenerRef l;
  if (l) { CFRunLoopRunInMode(kCFRunLoopDefaultMode, .3, false); printf("touches = %d begun, %d ended\n", taken, let_go); return; }
  CK(AUEventListenerCreate(touched, NULL, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode, .01, .01, &l));
  AudioUnitParameterID q[MOST]; UInt32 n = ids(au, q);
  for (UInt32 k = 0; k < n; k++) for (int end = 0; end < 2; end++) {
    AudioUnitEvent e = {.mEventType = end ? kAudioUnitEvent_EndParameterChangeGesture : kAudioUnitEvent_BeginParameterChangeGesture, .mArgument.mParameter = {au, q[k], kAudioUnitScope_Global, 0}};
    CK(AUEventListenerAddEventType(l, NULL, &e)); }
}
// what the editor has changed reaches the synth, and what that changes the editor
static void settle(void) { float l[BLOCK], r[BLOCK]; look(3); block(au, l, r); look(2); }
static void hold(double x, double y, double dx, double dy) {
  float l[BLOCK], r[BLOCK]; held = under(x, y);
  [held mouseMoved:event(NSEventTypeMouseMoved, x, y)]; look(2);
  [held mouseDown:event(NSEventTypeLeftMouseDown, x, y)]; look(3); block(au, l, r);
  heldX = x + dx; heldY = y + dy;
  for (int i = 1; i <= 10 && (dx || dy); i++) { [held mouseDragged:event(NSEventTypeLeftMouseDragged, x + dx * i / 10, y + dy * i / 10)]; look(1); }
}
// Two presses with a pass between them. The editor takes them for a double click if they come within 350 ms by the clock, so they are made again if
// this process was held up that long: then they were two single clicks.
static void twice(double x, double y) {
  __block double took;
  until("two quick presses", ^{
    held = under(x, y); [held mouseMoved:event(NSEventTypeMouseMoved, x, y)]; look(2);
    double from = NSProcessInfo.processInfo.systemUptime;
    for (int i = 0; i < 2; i++) {
      [held mouseDown:event(NSEventTypeLeftMouseDown, x, y)]; look(1); took = NSProcessInfo.processInfo.systemUptime - from;
      [held mouseUp:event(NSEventTypeLeftMouseUp, x, y)]; look(1); }
    return (BOOL)(took < .35); });
  held = nil; settle();
}
static void rest(double x, double y) {
  NSView *t = under(x, y); [t mouseMoved:event(NSEventTypeMouseMoved, x, y)];
  double from = NSProcessInfo.processInfo.systemUptime; until("the mouse to have rested", ^{ return (BOOL)(NSProcessInfo.processInfo.systemUptime - from > .6); });
}
static void away(void) { [[win.contentView hitTest:NSMakePoint(10, 10)] mouseExited:event(NSEventTypeMouseMoved, -1, -1)]; settle(); }
static void drop(void) { [held mouseUp:event(NSEventTypeLeftMouseUp, heldX, heldY)]; held = nil; settle(); }
// Counts the objects of a class from now on: one more when it is allocated, one less when it is deallocated.
static void count(Class k, long *n) {
  Class meta = object_getClass(k); SEL new = @selector(allocWithZone:), end = sel_registerName("dealloc");
  void *(*make)(void *, SEL, void *) = (void *)class_getMethodImplementation(meta, new);
  void (*free)(void *, SEL) = (void *)class_getMethodImplementation(k, end);
  class_replaceMethod(meta, new, imp_implementationWithBlock(^(void *of, void *zone) { ++*n; return make(of, new, zone); }), "@@:^v");
  class_replaceMethod(k, end, imp_implementationWithBlock(^(void *of) { --*n; free(of, end); }), "v@:");
}
static double heap(void) { malloc_statistics_t t; malloc_zone_statistics(0, &t); return t.size_in_use / 1048576.0; }
static double megabytes(void) {
  task_vm_info_data_t t; mach_msg_type_number_t n = TASK_VM_INFO_COUNT;
  if (task_info(mach_task_self(), TASK_VM_INFO, (task_info_t)&t, &n)) { fprintf(stderr, "no memory figure\n"); exit(1); }
  return t.phys_footprint / 1048576.0;
}
static void shut_editor(void) { [view removeFromSuperview]; view = nil; [win close]; win = nil; }
static void reopen(int times, double x, double y) {
  if (times <= 8 || win) { fprintf(stderr, "reopen: more than 8 times, and not after open\n"); exit(2); }
  static long views, contexts; count(NSOpenGLView.class, &views); count(NSOpenGLContext.class, &contexts);
  double was = 0, heaped = 0;
  for (int i = 0; i < times; i++) {
    @autoreleasepool {
      open_editor();
      switch (i % 4) {
        case 0: { NSView *v = view; [v removeFromSuperview]; if (i % 8) pump(.05); [win.contentView addSubview:v]; look(4);   // taken out and put back, which makes another
          CK(AudioUnitUninitialize(au)); if (i % 8) shut_editor(); else look(2); start(au, BLOCK); } break;   // and the unit stopped and started, with it open or closed in between
        case 1: [win close]; win = nil; view = nil; break;   // the window goes, and the editor with it
        case 2: { NSWindow *w = win; NSView *v = view; open_editor(); [v removeFromSuperview]; [w close]; } break;   // a second one takes over
        case 3: hold(x, y, 0, 0); drop(); hold(x + 5, y + 5, 0, 0); held = nil; break;   // a menu open in it, and the button down
      }
      if (view) shut_editor();
      if (i % 3 == 0) { opened(); shut_editor(); }   // closed before it has drawn
    }
    if (i % 2) pump(.05);   // every other time the next comes at once
    if (i == 7) { pump(.2); was = megabytes(); heaped = heap(); }
  }
  pump(.2); printf("reopen: %ld views and %ld contexts left, %.1f MB more, %.1f of it on the heap\n", views, contexts, megabytes() - was, heap() - heaped);
}
static void type(NSString *text) {
  NSView *t = [win.contentView hitTest:NSMakePoint(10, 10)];
  for (NSUInteger i = 0; i < text.length; i++) { NSString *c = [text substringWithRange:NSMakeRange(i, 1)];
    for (int up = 0; up < 2; up++) { NSEvent *e = [NSEvent keyEventWithType:up ? NSEventTypeKeyUp : NSEventTypeKeyDown location:NSZeroPoint modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime
        windowNumber:win.windowNumber context:nil characters:c charactersIgnoringModifiers:c isARepeat:NO keyCode:0];
      if (up) [t keyUp:e]; else [t keyDown:e]; look(1); } }
  settle();
}
// what a file dragged from the Finder looks like to a view
@interface Dragged : NSObject @property NSPasteboard *draggingPasteboard; @end
@implementation Dragged
- (NSPoint)draggingLocation { return NSMakePoint(200, 200); }
- (NSDragOperation)draggingSourceOperationMask { return NSDragOperationCopy; }
@end
static void onto(NSString *file) {
  NSView *t = [win.contentView hitTest:NSMakePoint(200, 200)]; while (t && !t.registeredDraggedTypes.count) t = t.superview;
  if (!t) { printf("onto: no view takes files\n"); return; }
  // not pasteboardWithUniqueName: when several of these start at once, another one now and then takes over what that gives
  Dragged *d = [Dragged new]; d.draggingPasteboard = [NSPasteboard pasteboardWithName:[NSString stringWithFormat:@"auhost %d", getpid()]];
  [d.draggingPasteboard declareTypes:@[NSFilenamesPboardType] owner:nil];
  NSString *path = [NSURL fileURLWithPath:file].path; if (![d.draggingPasteboard setPropertyList:@[path] forType:NSFilenamesPboardType]) { fprintf(stderr, "no pasteboard\n"); exit(1); }
  id<NSDraggingInfo> info = (id)d; BOOL took = [t draggingEntered:info] != NSDragOperationNone; look(1);
  long before = filesRead; if (took) { [t draggingUpdated:info]; look(1); took = [t performDragOperation:info]; }
  printf("onto: %s\n", took ? "taken" : "refused"); [d.draggingPasteboard releaseGlobally];
  if (took) until("the file to be read", ^{ return (BOOL)(filesRead > before); }); settle();
}
static void rclick(double x, double y) {
  NSView *t = under(x, y);
  [t mouseMoved:event(NSEventTypeMouseMoved, x, y)]; look(2);
  [t rightMouseDown:event(NSEventTypeRightMouseDown, x, y)]; look(3); [t rightMouseUp:event(NSEventTypeRightMouseUp, x, y)]; settle();
}
static void ctl(NSString *line, BOOL good) {
  static FILE *f;   // stays connected: the synth lets a client's notes go when it leaves
  if (!f) {
    glob_t g; NSString *p = [NSString stringWithFormat:@"%@/Library/Caches/vintage-synths/*-%d-*.sock", NSHomeDirectory(), getpid()];
    if (glob(p.UTF8String, 0, 0, &g)) { fprintf(stderr, "no control socket\n"); exit(1); }
    struct sockaddr_un a = {.sun_family = AF_UNIX}; strlcpy(a.sun_path, g.gl_pathv[0], sizeof a.sun_path); globfree(&g);
    int s = socket(AF_UNIX, SOCK_STREAM, 0); if (connect(s, (void *)&a, sizeof a)) { perror("connect"); exit(1); }
    f = fdopen(s, "r");
  }
  line = [line stringByAppendingString:@"\n"]; write(fileno(f), line.UTF8String, strlen(line.UTF8String));
  char *r = 0; size_t z = 0; if (getline(&r, &z, f) < 0) { fprintf(stderr, "no answer\n"); exit(1); }
  printf("ctl %s", r); BOOL ok = strstr(r, "\"ok\":true") != 0; free(r); if (ok != good) exit(1);
  float x[BLOCK], y[BLOCK]; block(au, x, y);
}
static void state(void) {
  CFPropertyListRef p; UInt32 z = sizeof p; CK(AudioUnitGetProperty(au, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &p, &z));
  AudioUnit b = make(); AudioUnitParameterID a[MOST]; UInt32 n = ids(b, a); int bad = 0; float l[BLOCK], r[BLOCK];
  for (UInt32 i = 0; i < n; i++) CK(AudioUnitSetParameter(b, a[i], kAudioUnitScope_Global, 0, pinfo(b, a[i]).maxValue, 0));
  block(b, l, r); CK(AudioUnitSetProperty(b, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &p, sizeof p)); block(b, l, r);
  for (UInt32 i = 0; i < n; i++) if (fabsf(val(au, a[i]) - val(b, a[i])) > 1e-4) bad++;
  printf("state: %d of %u parameters differ after restoring\n", bad, n); if (bad) exit(1);
  // the same damaged: cut short, a length that isn't true, noise; each must leave b as it is
  NSDictionary *good = (__bridge NSDictionary *)p; NSData *d = good[@"data"];
  NSMutableData *lies = [d mutableCopy], *noise = [NSMutableData dataWithLength:1 << 20];
  memset(lies.mutableBytes, 0x7f, 8); arc4random_buf(noise.mutableBytes, noise.length);
  for (NSData *x in @[[d subdataWithRange:NSMakeRange(0, d.length / 2)], [d subdataWithRange:NSMakeRange(0, 5)], lies, noise]) {
    NSMutableDictionary *m = [good mutableCopy]; m[@"data"] = x; CFPropertyListRef q = (__bridge CFPropertyListRef)m;
    AudioUnitSetProperty(b, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &q, sizeof q); block(b, l, r);
    CFPropertyListRef now; z = sizeof now; CK(AudioUnitGetProperty(b, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &now, &z));
    if (![((__bridge NSDictionary *)now)[@"data"] isEqual:d]) bad++;
  }
  printf("state: %d of 4 damaged states changed something\n", bad); if (bad) exit(1);
  AudioComponentInstanceDispose(b);
}
static void save(NSString *f) {
  CFPropertyListRef p; UInt32 z = sizeof p; CK(AudioUnitGetProperty(au, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &p, &z));
  if (![CFBridgingRelease(p) writeToFile:f atomically:YES]) { fprintf(stderr, "can't write %s\n", f.UTF8String); exit(1); }
}
static void load(NSString *f) {
  NSDictionary *d = [NSDictionary dictionaryWithContentsOfFile:f]; if (!d) { fprintf(stderr, "can't read %s\n", f.UTF8String); exit(1); }
  CFPropertyListRef p = (__bridge CFPropertyListRef)d; CK(AudioUnitSetProperty(au, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &p, sizeof p));
}
int main(int c, char **v) { @autoreleasepool {
  if (c < 3) { fprintf(stderr, "auhost DYLIB SUBTYPE actions...\n"); return 2; }
  setenv("VINTAGE_SYNTHS_GLOW", "0", 0);   // whatever this Mac's own setting is
  [NSApplication sharedApplication]; [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory]; rec = [NSMutableData data];
  void *h = dlopen(v[1], RTLD_NOW); if (!h) { fprintf(stderr, "%s\n", dlerror()); return 1; }
  const char *s = v[2], *colon = strchr(s, ':');
  BOOL keys = !strncmp(s, "aumf", 4); char factory[] = "GetPluginFactoryAUV2_1"; if (!strstr(s, "@1")) factory[20] = 0;
  if (colon) { effect = YES; chained = colon[-1] == '+'; if (s[4] == '1') { ins = 1; if (s[5] == '1') outs = 1; } s = colon + 1; }
  AudioComponentDescription d = {keys ? 'aumf' : effect ? 'aufx' : 'aumu', s[0] << 24 | s[1] << 16 | s[2] << 8 | s[3], 'Dpvy', 0, 0};
  Dl_info own; dladdr(dlsym(h, factory), &own); plugin = own.dli_fbase;
  otherHook = pthread_introspection_hook_install(thread);
  comp = AudioComponentRegister(&d, CFSTR("Dpvy: test"), 0x7fffffff, (AudioComponentFactoryFunction)dlsym(h, factory));
  au = make(); CK(AudioUnitAddPropertyListener(au, kAudioUnitProperty_Latency, newLatency, NULL)); CK(AudioUnitAddPropertyListener(au, kAudioUnitProperty_TailTime, newTail, NULL));
  for (int i = 3; i < c; i++) {
    NSString *a = @(v[i]);
#define ARG (i + 1 < c ? v[++i] : (fprintf(stderr, "%s needs more\n", a.UTF8String), exit(2), ""))
    if ([a isEqual:@"info"]) {
      CFRunLoopRunInMode(kCFRunLoopDefaultMode, .1, false);   // what the plug-in has to say it says from here
      AudioUnitParameterID q[MOST]; UInt32 n = ids(au, q); printf("%u parameters\n", n);
      for (UInt32 k = 0; k < n; k++) { AudioUnitParameterInfo f = pinfo(au, q[k]); printf("  %-14s %g..%g now %g\n", ((__bridge NSString *)f.cfNameString).UTF8String, f.minValue, f.maxValue, val(au, q[k])); }
      Float64 t; UInt32 z = sizeof t; CK(AudioUnitGetProperty(au, kAudioUnitProperty_Latency, kAudioUnitScope_Global, 0, &t, &z)); printf("latency %.0f samples\ntold of another %d times\noutputs %u\n", t * SR, latencies, buses);
      if (effect) { CK(AudioUnitGetProperty(au, kAudioUnitProperty_TailTime, kAudioUnitScope_Global, 0, &t, &z)); printf("tail %.3f s\n", t); }
      printf("told its tail %d times, last %.3f s\n", tails, told_tail);
      printf("clock %.2f s\n", clock_gettime_nsec_np(CLOCK_UPTIME_RAW) / 1e9);
    } else if ([a isEqual:@"ids"]) {
      AudioUnitParameterID q[MOST]; UInt32 n = ids(au, q); for (UInt32 k = 0; k < n; k++) printf("%u%s", (unsigned)q[k], k + 1 < n ? " " : "\n");
    } else if ([a isEqual:@"hear"]) { heard_bus = atoi(ARG); if (heard_bus >= buses) { fprintf(stderr, "there are %u outputs\n", buses); return 1; } }
    else if ([a isEqual:@"set"]) { NSArray *p = [@(ARG) componentsSeparatedByString:@"="]; CK(AudioUnitSetParameter(au, find(p[0]), kAudioUnitScope_Global, 0, [p[1] floatValue], 0)); }
    else if ([a isEqual:@"get"]) { NSString *n = @(ARG); printf("%s = %.4f\n", n.UTF8String, val(au, find(n))); }
    else if ([a isEqual:@"touches"]) touches();
    else if ([a isEqual:@"midi"]) { long x = strtol(ARG, 0, 16), y = strtol(ARG, 0, 16), z = strtol(ARG, 0, 16); CK(MusicDeviceMIDIEvent(au, x, y, z, 0)); }
    else if ([a isEqual:@"tone"]) { hz = atof(ARG); level = atof(ARG); }
    else if ([a isEqual:@"feed"]) file = sound(ARG);
    else if ([a isEqual:@"side"]) side = sound(ARG);
    else if ([a isEqual:@"tempo"]) tempo = atof(ARG);
    else if ([a isEqual:@"play"]) { beat = atof(ARG); playing = YES; }
    else if ([a isEqual:@"stop"]) playing = NO;
    else if ([a isEqual:@"offline"]) { UInt32 on = atoi(ARG); CK(AudioUnitSetProperty(au, kAudioUnitProperty_OfflineRender, kAudioUnitScope_Global, 0, &on, sizeof on)); }
    else if ([a isEqual:@"idle"]) { idle = YES; CK(AudioUnitUninitialize(au)); }
    else if ([a isEqual:@"rate"]) { SR = atof(ARG); start(au, atoi(ARG)); idle = NO; }
    else if ([a isEqual:@"run"]) run(atof(ARG), NO);
    else if ([a isEqual:@"live"]) run(atof(ARG), YES);
    else if ([a isEqual:@"wait"]) CFRunLoopRunInMode(kCFRunLoopDefaultMode, atof(ARG), false);
    else if ([a isEqual:@"cost"]) cost(atof(ARG));
    else if ([a isEqual:@"wav"]) wav(@(ARG));
    else if ([a isEqual:@"raw"]) [rec writeToFile:@(ARG) atomically:YES];
    else if ([a isEqual:@"save"]) save(@(ARG));
    else if ([a isEqual:@"load"]) load(@(ARG));
    else if ([a isEqual:@"open"]) open_editor();
    else if ([a isEqual:@"reopen"]) { int n = atoi(ARG); double x = atof(ARG), y = atof(ARG); reopen(n, x, y); }
    else if ([a isEqual:@"shot"]) shot(@(ARG));
    else if ([a isEqual:@"film"]) { NSString *d = @(ARG); film(d, atof(ARG)); }
    else if ([a isEqual:@"rclick"]) { double x = atof(ARG), y = atof(ARG); rclick(x, y); }
    else if ([a isEqual:@"onto"]) onto(@(ARG));
    else if ([a isEqual:@"type"]) type(@(ARG));
    else if ([a isEqual:@"click"]) { double x = atof(ARG), y = atof(ARG); hold(x, y, 0, 0); drop(); }
    else if ([a isEqual:@"twice"]) { double x = atof(ARG), y = atof(ARG); twice(x, y); }
    else if ([a isEqual:@"drag"]) { double x = atof(ARG), y = atof(ARG), dy = atof(ARG); hold(x, y, 0, dy); drop(); }
    else if ([a isEqual:@"pull"] || [a isEqual:@"hold"]) {
      double x = atof(ARG), y = atof(ARG), dx = atof(ARG), dy = atof(ARG); hold(x, y, dx, dy); if ([a isEqual:@"pull"]) drop(); }
    else if ([a isEqual:@"drop"]) drop();
    else if ([a isEqual:@"rest"]) { double x = atof(ARG), y = atof(ARG); rest(x, y); }
    else if ([a isEqual:@"away"]) away();
    else if ([a isEqual:@"force"]) { Pressure *e = [Pressure new]; e->st = atoi(ARG); e->pr = atof(ARG); pressed = e;
      method_setImplementation(class_getInstanceMethod(NSApplication.class, @selector(currentEvent)), (IMP)current); settle(); }
    else if ([a isEqual:@"ctl"]) ctl(@(ARG), YES);
    else if ([a isEqual:@"ctlbad"]) ctl(@(ARG), NO);
    else if ([a isEqual:@"state"]) state();
    else { fprintf(stderr, "unknown action %s\n", v[i]); return 2; }
  }
  if (win) { [view removeFromSuperview]; [win close]; pump(.1); }
  AudioComponentInstanceDispose(au);
} return 0; }
