// Opens a built plug-in's panel as a VST3 host does, takes it out of its place and puts it back. No sound, and nothing comes to the front.
//   clang++ -std=c++17 -x objective-c++ -fobjc-arc -I vendor/clap-wrapper/external/vst3sdk scripts/vst3view.cpp -framework AppKit -o vst3view        (Windows: check-windows.sh)
//   vst3view PLUG-IN            the file inside the bundle
// IPlugView has `removed` and `attached` for that, and a host may call them on one view as often as it likes: at once or later, for the same parent or
// another, and when the old parent has gone. Each time the panel must leave the old one, and be drawn and work in the new one (F-2080). Exits with 1 if not.
#define INIT_CLASS_IID
#include <pluginterfaces/base/funknown.h>
#include <pluginterfaces/base/ipluginbase.h>
#include <pluginterfaces/gui/iplugview.h>
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivstcomponent.h>
#include <pluginterfaces/vst/ivsteditcontroller.h>
#include <pluginterfaces/vst/ivsthostapplication.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <set>
#include <vector>
#ifdef _WIN32
#define NOMINMAX   // its max is a macro
#include <windows.h>
#include <GL/gl.h>
#else
#import <AppKit/AppKit.h>
#include <dlfcn.h>
#endif
using namespace Steinberg;
using namespace Steinberg::Vst;

static int failed;
static void fail(const char *why) { printf("FAIL %s\n", why); failed = 1; }
#define NEED(x) do { if (!(x)) { printf("FAIL %s\n", #x); fflush(stdout); exit(1); } } while (0)

// ---- What a host gives a panel: a place for it. `look` lets the panel do what it has to.
#ifdef _WIN32
static const FIDString KIND = kPlatformTypeHWND;
static void look(double s) {
  DWORD t = GetTickCount();
  for (MSG m; GetTickCount() - t < s * 1000;) {
    while (PeekMessage(&m, nullptr, 0, 0, PM_REMOVE)) { TranslateMessage(&m); DispatchMessage(&m); }
    Sleep(5);
  }
}
// It draws with OpenGL, which GDI can't always read back, so its SwapBuffers import is pointed here, where the finished picture is still in the back buffer
static std::set<DWORD> seen;
static BOOL WINAPI swap(HDC dc) {
  RECT r; GetClientRect(WindowFromDC(dc), &r); std::vector<DWORD> px(r.right * r.bottom);
  glReadPixels(0, 0, r.right, r.bottom, 0x80E1 /* GL_BGRA */, GL_UNSIGNED_BYTE, px.data());
  seen.clear(); for (size_t i = 0; i < px.size(); i += 7) seen.insert(px[i] & 0xffffff);
  return SwapBuffers(dc);
}
static bool hook(BYTE *m, void *want, void *ours) {
  auto nt = (IMAGE_NT_HEADERS *)(m + ((IMAGE_DOS_HEADER *)m)->e_lfanew);
  auto d = (IMAGE_IMPORT_DESCRIPTOR *)(m + nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress);
  for (; d->Name; d++)
    for (auto t = (void **)(m + d->FirstThunk); *t; t++)
      if (*t == want) { DWORD old; VirtualProtect(t, sizeof *t, PAGE_READWRITE, &old); *t = ours; VirtualProtect(t, sizeof *t, old, &old); return true; }
  return false;
}
struct Place {
  HWND w;
  Place(int width, int height) {
    static WNDCLASSA c; if (!c.lpszClassName) { c.lpfnWndProc = DefWindowProcA; c.hInstance = GetModuleHandle(nullptr); c.lpszClassName = "vst3view"; RegisterClassA(&c); }
    w = CreateWindowExA(WS_EX_NOACTIVATE, "vst3view", "panel", WS_POPUP | WS_CLIPCHILDREN, 0, 0, width, height, nullptr, nullptr, c.hInstance, nullptr);
    ShowWindow(w, SW_SHOWNOACTIVATE);
  }
  ~Place() { DestroyWindow(w); }
  void *parent() { return w; }
  bool empty() { return !GetWindow(w, GW_CHILD); }
  void size(int width, int height) { SetWindowPos(w, nullptr, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE); }
  int colours() { return empty() ? 0 : (int)seen.size(); }
  // the button goes down here, the mouse moves there, and it comes up
  void drag(int x, int y, int dx, int dy) {
    HWND c = GetWindow(w, GW_CHILD); if (!c) return;
    // At the first move Windows says that the mouse has left, as the real pointer is elsewhere. Before the press that would lose its place, so the press
    // follows at once; after it a leaving does no harm, and one is always sent.
    PostMessageA(c, WM_MOUSEMOVE, 0, MAKELPARAM(x, y)); PostMessageA(c, WM_LBUTTONDOWN, MK_LBUTTON, MAKELPARAM(x, y)); PostMessageA(c, WM_MOUSELEAVE, 0, 0); look(.3);
    for (int i = 1; i <= 2; i++) { PostMessageA(c, WM_MOUSEMOVE, MK_LBUTTON, MAKELPARAM(x + dx * i / 2, y + dy * i / 2)); look(.3); }
    PostMessageA(c, WM_LBUTTONUP, 0, MAKELPARAM(x + dx, y + dy)); look(.5);
  }
};
#else
static const FIDString KIND = kPlatformTypeNSView;
static void look(double s) { @autoreleasepool { [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:s]]; } }
@interface TestWindow : NSWindow @end
@implementation TestWindow
- (NSRect)constrainFrameRect:(NSRect)r toScreen:(NSScreen *)s { return r; }
- (NSWindowOcclusionState)occlusionState { return NSWindowOcclusionStateVisible; }   // it draws behind a locked screen too
@end
struct Place {
  TestWindow *w; NSView *v;
  Place(int width, int height) { @autoreleasepool {
    w = [[TestWindow alloc] initWithContentRect:NSMakeRect(60, 100, width, height) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    w.releasedWhenClosed = NO; w.level = CGWindowLevelForKey(kCGMinimumWindowLevelKey) + 1;
    v = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, width, height)]; [w.contentView addSubview:v]; [w orderFrontRegardless];
  } }
  ~Place() { @autoreleasepool { [v removeFromSuperview]; v = nil; [w orderOut:nil]; w = nil; } }
  void *parent() { return (__bridge void *)v; }
  bool empty() { return !v.subviews.count; }
  void size(int width, int height) { [w setContentSize:NSMakeSize(width, height)]; [v setFrame:NSMakeRect(0, 0, width, height)]; }
  // a panel has hundreds; a place that nobody draws in has one
  int colours() { @autoreleasepool {
    static auto cap = (CGImageRef (*)(CGRect, uint32_t, uint32_t, uint32_t))dlsym(RTLD_DEFAULT, "CGWindowListCreateImage");
    CGImageRef g = cap(CGRectNull, 1 << 3, (uint32_t)w.windowNumber, 1); if (!g) return 0;
    NSBitmapImageRep *r = [[NSBitmapImageRep alloc] initWithCGImage:g]; CGImageRelease(g);
    std::set<NSUInteger> seen; NSUInteger p[5];
    for (long y = 0; y < r.pixelsHigh; y += 7) for (long x = 0; x < r.pixelsWide; x += 7) { [r getPixel:p atX:x y:y]; seen.insert(p[0] << 16 | p[1] << 8 | p[2]); }
    return (int)seen.size();
  } }
  void drag(int x, int y, int dx, int dy) { @autoreleasepool {
    NSView *e = v.subviews.firstObject; if (!e) return;
    auto at = [&](NSEventType t, int x, int y) {
      return [NSEvent mouseEventWithType:t location:[e convertPoint:NSMakePoint(x, e.isFlipped ? y : e.bounds.size.height - y) toView:nil] modifierFlags:0
        timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:w.windowNumber context:nil eventNumber:0 clickCount:1 pressure:1]; };
    [e mouseMoved:at(NSEventTypeMouseMoved, x, y)]; [e mouseDown:at(NSEventTypeLeftMouseDown, x, y)]; look(.3);
    for (int i = 1; i <= 2; i++) { [e mouseDragged:at(NSEventTypeLeftMouseDragged, x + dx * i / 2, y + dy * i / 2)]; look(.3); }
    [e mouseUp:at(NSEventTypeLeftMouseUp, x + dx, y + dy)]; look(.5);
  } }
};
#endif

// ---- The host
#define ONE_ONLY uint32 PLUGIN_API addRef() override { return 1; } uint32 PLUGIN_API release() override { return 1; }
#define KNOWS(I) tresult PLUGIN_API queryInterface(const TUID id, void **o) override { \
  bool it = FUnknownPrivate::iidEqual(id, I::iid) || FUnknownPrivate::iidEqual(id, FUnknown::iid); *o = it ? this : nullptr; return it ? kResultOk : kNoInterface; } ONE_ONLY
struct Host : IHostApplication {
  tresult PLUGIN_API getName(String128 name) override { name[0] = 'v'; name[1] = 0; return kResultOk; }
  tresult PLUGIN_API createInstance(TUID, TUID, void **o) override { *o = nullptr; return kResultFalse; }
  KNOWS(IHostApplication)
};
struct Handler : IComponentHandler {
  tresult PLUGIN_API beginEdit(ParamID) override { return kResultOk; }
  tresult PLUGIN_API performEdit(ParamID, ParamValue) override { return kResultOk; }
  tresult PLUGIN_API endEdit(ParamID) override { return kResultOk; }
  tresult PLUGIN_API restartComponent(int32) override { return kResultOk; }
  KNOWS(IComponentHandler)
};
struct Frame : IPlugFrame {
  Place *in = nullptr;
  tresult PLUGIN_API resizeView(IPlugView *view, ViewRect *r) override {
    if (!in) return kResultFalse;
    in->size(r->getWidth(), r->getHeight()); return view->onSize(r);
  }
  KNOWS(IPlugFrame)
};
static Frame frame;

static bool pictures = true;   // whether this computer gives one: the first panel tells
#ifdef _WIN32
static const bool MAY_SKIP = true;    // winhost.c has looked already whether it draws
#else
static const bool MAY_SKIP = false;   // a blank panel is a fault
#endif
static void attach(IPlugView *v, Place *p, const char *when) {
#ifdef _WIN32
  seen.clear();
#endif
  frame.in = p; NEED(v->attached(p->parent(), KIND) == kResultOk);
  static bool first = true; int n = 0; for (int i = 0; i < (pictures ? 40 : 10) && n < 100; i++) { look(.1); n = p->colours(); }
  if (MAY_SKIP && first && n < 2 && !p->empty()) { puts("skip what the VST3's panel shows: its first picture is blank, though it is in its place"); pictures = false; }
  first = false; if (!pictures) { if (p->empty()) { printf("FAIL %s: nothing is in its place\n", when); failed = 1; } return; }
  char t[160]; snprintf(t, sizeof t, "%s: the panel has %d colours%s", when, n, p->empty() ? ", and nothing is in its place" : ""); if (n < 100) fail(t);
}
static void take_out(IPlugView *v, Place *p) {
  NEED(v->removed() == kResultOk); frame.in = nullptr;
  if (!p->empty()) fail("removed from its place, it is still there");
}

int main(int argc, char **argv) {
  if (argc != 2) { puts("usage: vst3view PLUG-IN"); return 1; }
  setvbuf(stdout, nullptr, _IONBF, 0);
#ifdef _WIN32
  HMODULE m = LoadLibraryA(argv[1]); if (!m) { printf("FAIL %s doesn't load: error %lu\n", argv[1], GetLastError()); return 1; }
  auto find = [&](const char *n) { return (void *)GetProcAddress(m, n); };
  auto enter = (bool (*)())find("InitDll"); if (enter) enter();
  NEED(hook((BYTE *)m, (void *)GetProcAddress(GetModuleHandleA("gdi32"), "SwapBuffers"), (void *)swap));
#else
  [NSApplication sharedApplication]; [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory]; [NSApp finishLaunching];
  void *m = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL); if (!m) { printf("FAIL %s\n", dlerror()); return 1; }
  auto find = [&](const char *n) { return dlsym(m, n); };
  auto enter = (bool (*)(void *))find("bundleEntry"); if (enter) enter(nullptr);
#endif
  auto get = (IPluginFactory * (PLUGIN_API *)()) find("GetPluginFactory"); NEED(get);
  IPluginFactory *f = get(); PClassInfo k; static Host host; static Handler handler;
  int32 i = 0; while (i < f->countClasses() && (f->getClassInfo(i, &k) != kResultOk || strcmp(k.category, kVstAudioEffectClass))) i++;
  NEED(i < f->countClasses());
  IComponent *c = nullptr; NEED(f->createInstance(k.cid, IComponent::iid, (void **)&c) == kResultOk && c->initialize(&host) == kResultOk);
  IEditController *e = nullptr; NEED(c->queryInterface(IEditController::iid, (void **)&e) == kResultOk && e->setComponentHandler(&handler) == kResultOk);

  // active, as in a host that plays: only then does the wrapper pass on what the panel asks for
  IAudioProcessor *a = nullptr; NEED(c->queryInterface(IAudioProcessor::iid, (void **)&a) == kResultOk);
  ProcessSetup setup = {kRealtime, kSample32, 512, 48000}; NEED(a->setupProcessing(setup) == kResultOk && c->setActive(true) == kResultOk);

  IPlugView *v = e->createView(ViewType::kEditor); NEED(v && v->isPlatformTypeSupported(KIND) == kResultOk);
  ViewRect r; NEED(v->setFrame(&frame) == kResultOk && v->getSize(&r) == kResultOk); int w = r.getWidth(), h = r.getHeight();
  auto p = new Place(w, h); attach(v, p, "opened");
  take_out(v, p); attach(v, p, "put back in the same place");
  auto other = new Place(w, h); take_out(v, p); delete p; attach(v, p = other, "put in another place");
  take_out(v, p); delete p; look(.3); p = new Place(w, h); attach(v, p, "put in another place later");
  // what a host may ask for meanwhile
  take_out(v, p); delete p; v->setFrame(nullptr); look(.1); v->canResize(); ViewRect s = r; v->checkSizeConstraint(&s); v->onFocus(false); v->setFrame(&frame);
  NEED(v->getSize(&s) == kResultOk); if (s.getWidth() != w || s.getHeight() != h) fail("out of its place it has another size"); v->onSize(&s);
  p = new Place(w, h); attach(v, p, "put back after questions");
  // it still reaches the host: its corner is dragged, and it asks for less room
  p->drag(w - 6, h - 6, -w / 8, -h / 8); v->getSize(&s);
  if (s.getWidth() >= w || s.getWidth() < w / 2) { char t[99]; snprintf(t, sizeof t, "its corner was dragged, and it is %d wide, before %d", s.getWidth(), w); fail(t); }
  take_out(v, p); if (v->release()) fail("somebody keeps the view");
  delete p; look(.2);
  // closed without `removed`, and never opened
  v = e->createView(ViewType::kEditor); v->setFrame(&frame); v->getSize(&s); p = new Place(s.getWidth(), s.getHeight()); attach(v, p, "a new view");
  if (v->release()) fail("somebody keeps the second view"); if (!p->empty()) fail("released, it is still in its place");
  delete p; look(.2); v = e->createView(ViewType::kEditor); v->getSize(&s); v->release(); look(.1);
  c->setActive(false); a->release(); e->setComponentHandler(nullptr); e->release(); c->terminate(); c->release(); f->release();
  if (!failed) printf("ok   %s: the VST3's panel is taken out and put back\n", k.name);
  return failed;
}
