// The smallest Windows CLAP host, for checks under Wine or on Windows. Loads a synth, plays a note (an effect
// gets a tone to work on), opens its editor in a window
// for a moment, twice, saves a picture of it, unloads the synth just after closing a third, and prints one line for each. No sound. Exits with 1 if anything failed.
//   x86_64-w64-mingw32-clang -O1 -I vendor/clap-wrapper/external/clap/include scripts/winhost.c -o winhost.exe -lopengl32 -lgdi32 -luser32
//   winhost.exe Mono-R82.clap editor.bmp [no-extensions | no-context | no-shaders]
// The last argument simulates a computer whose graphics can't show the editor. It must then say so, and go on playing.
#include <clap/clap.h>
#include <windows.h>
#include <GL/gl.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const void *no_ext(const clap_host_t *h, const char *id) { return NULL; }
static void nothing(const clap_host_t *h) {}
static const clap_host_t HOST = {{CLAP_VERSION_MAJOR, CLAP_VERSION_MINOR, CLAP_VERSION_REVISION}, NULL, "winhost", "Dpvy", "", "1", no_ext, nothing, nothing, nothing};

static clap_event_note_t on = {{sizeof on, 0, 0 /* CLAP_CORE_EVENT_SPACE_ID, which Microsoft's C does not take for a constant */, CLAP_EVENT_NOTE_ON, 0}, -1, 0, 0, 57, 0.8};
static int first = 1;
static uint32_t ev_n(const clap_input_events_t *l) { return first; }
static const clap_event_header_t *ev_get(const clap_input_events_t *l, uint32_t i) { return &on.header; }
static bool ev_push(const clap_output_events_t *l, const clap_event_header_t *e) { return true; }

static int failed;
static const char *ok(int good) { failed |= !good; return good ? "ok  " : "FAIL"; }
#define DIE(...) do { printf("FAIL " __VA_ARGS__); puts(""); fflush(stdout); ExitProcess(1); } while (0)

// The editor draws with OpenGL, whose pixels GDI can't always read back. So its SwapBuffers import is pointed here, where its
// context is current and the finished frame is still in the back buffer.
static int frames, cx, cy;
static DWORD *px;
static char renderer[128] = "nothing";
static BOOL WINAPI swap(HDC dc) {
  frames++;
  snprintf(renderer, sizeof renderer, "%s", (const char *)glGetString(GL_RENDERER));
  glReadPixels(0, 0, cx, cy, 0x80E1 /* GL_BGRA */, GL_UNSIGNED_BYTE, px);
  return SwapBuffers(dc);
}

// Windows' own OpenGL 1.1 has no extensions; an old driver has them but gives no 3.2 context; a broken one lacks a function.
static const char *lacks;
static HGLRC WINAPI no_context(HDC dc, HGLRC share, const int *attribs) { return NULL; }
static PROC WINAPI poor_opengl(LPCSTR name) {
  if (!strcmp(lacks, "no-extensions")) return NULL;
  if (!strcmp(lacks, "no-context") && !strcmp(name, "wglCreateContextAttribsARB")) return (PROC)no_context;
  if (!strcmp(lacks, "no-shaders") && !strcmp(name, "glCreateShader")) return NULL;
  return wglGetProcAddress(name);
}

static int hook(BYTE *m, HMODULE from, const char *name, void *ours) {
  IMAGE_NT_HEADERS *nt = (void *)(m + ((IMAGE_DOS_HEADER *)m)->e_lfanew);
  IMAGE_IMPORT_DESCRIPTOR *d = (void *)(m + nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress);
  void *want = GetProcAddress(from, name);
  for (; d->Name; d++)
    for (void **t = (void *)(m + d->FirstThunk); *t; t++)
      if (*t == want) {
        DWORD old;
        VirtualProtect(t, sizeof *t, PAGE_READWRITE, &old);
        *t = ours;
        VirtualProtect(t, sizeof *t, old, &old);
        return 1;
      }
  return 0;
}

static void bmp(const char *file) {
  BITMAPFILEHEADER fh = {0x4D42, 54 + cx * cy * 4, 0, 0, 54};
  BITMAPINFOHEADER bh = {sizeof bh, cx, cy, 1, 32, BI_RGB};
  FILE *f = fopen(file, "wb");
  if (!f) DIE("can't write %s", file);
  fwrite(&fh, 14, 1, f); fwrite(&bh, 40, 1, f); fwrite(px, 4, cx * cy, f); fclose(f);
}

static const clap_plugin_t *p;
static float play(void) {
  static float l[512], r[512], tone[512]; float *ch[2] = {l, r}, *both[2] = {tone, tone}, peak = 0;
  const clap_plugin_audio_ports_t *ports = p->get_extension(p, CLAP_EXT_AUDIO_PORTS);
  int effect = ports && ports->count(p, true);
  for (int i = 0; i < 512; i++) tone[i] = 0.3f * sinf(i * 6.2831853f * 4 / 512);
  clap_audio_buffer_t input = {both, NULL, 2, 0, 0};
  clap_audio_buffer_t out = {ch, NULL, 2, 0, 0};
  clap_input_events_t in = {NULL, ev_n, ev_get}; clap_output_events_t oe = {NULL, ev_push};
  clap_process_t pr = {0, 512, NULL, effect ? &input : NULL, &out, effect, 1, &in, &oe};
  first = 1;
  for (int b = 0; b < 94; b++, first = 0) {
    p->process(p, &pr);
    for (int i = 0; i < 512; i++) peak = fmaxf(peak, fabsf(l[i]));
  }
  return peak;
}

static void pump(DWORD ms) {
  DWORD t = GetTickCount();
  for (MSG msg; GetTickCount() - t < ms;) {
    while (PeekMessage(&msg, NULL, 0, 0, PM_REMOVE)) { TranslateMessage(&msg); DispatchMessage(&msg); }
    Sleep(5);
  }
}

static void editor(const clap_plugin_gui_t *g, HWND w, const char *file) {
  if (!g->create(p, CLAP_WINDOW_API_WIN32, false)) DIE("gui create");
  clap_window_t cw = {CLAP_WINDOW_API_WIN32}; cw.win32 = w;
  frames = 0;
  memset(px, 0, cx * cy * 4);
  if (!g->set_parent(p, &cw)) DIE("gui set_parent");
  g->show(p);
  pump(1500);
  int differ = 0, n = 0;
  if (lacks) {
    char text[512] = ""; RECT r = {0};
    for (HWND c = GetWindow(w, GW_CHILD); c; c = GetWindow(c, GW_HWNDNEXT)) { n++; GetWindowTextA(c, text, sizeof text); GetClientRect(c, &r); }
    HDC dc = GetDC(w), mem = CreateCompatibleDC(dc);
    BITMAPINFO bi = {{sizeof bi.bmiHeader, cx, cy, 1, 32, BI_RGB}}; void *bits;
    HBITMAP b = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &bits, NULL, 0);
    SelectObject(mem, b); BitBlt(mem, 0, 0, cx, cy, dc, 0, 0, SRCCOPY); GdiFlush(); memcpy(px, bits, cx * cy * 4);
    printf("%s %d windows in the editor's place, %ld x %ld: %s\n", ok(n == 1 && !frames && strstr(text, "OpenGL") && r.right >= cx), n, r.right, r.bottom, text);
    float peak = play();
    printf("%s and it still plays, peak %.4f\n", ok(peak > 0.01), peak);
  } else {
    for (int i = 1; i < cx * cy; i++) differ += px[i] != px[i - 1];
    printf("%s editor drew %d frames, %d x %d, %d pixels differ from their neighbour, by %s\n", ok(frames && differ > 1000), frames, cx, cy, differ, renderer);
  }
  bmp(file);
  g->destroy(p);
  pump(100);
  printf("%s editor closed\n", ok(!GetWindow(w, GW_CHILD))); fflush(stdout);
}

int main(int argc, char **argv) {
  if (argc < 3) DIE("usage: winhost.exe plug-in.clap picture.bmp [no-extensions | no-context | no-shaders]");
  HMODULE m = LoadLibraryA(argv[1]);
  if (!m) DIE("load: error %lu", GetLastError());
  const clap_plugin_entry_t *e = (void *)GetProcAddress(m, "clap_entry");
  if (!e || !e->init(argv[1])) DIE("entry");
  const clap_plugin_factory_t *f = e->get_factory(CLAP_PLUGIN_FACTORY_ID);
  const clap_plugin_descriptor_t *d = f->get_plugin_descriptor(f, 0);
  p = f->create_plugin(f, &HOST, d->id);
  if (!p || !p->init(p)) DIE("create");
  printf("ok   loaded %s %s\n", d->name, d->version);

  p->activate(p, 48000, 32, 512); p->start_processing(p);
  float peak = play();
  printf("%s one second of A3, peak %.4f\n", ok(peak > 0.01), peak); fflush(stdout);

  const clap_plugin_gui_t *g = p->get_extension(p, CLAP_EXT_GUI);
  if (!g || !g->is_api_supported(p, CLAP_WINDOW_API_WIN32, false)) DIE("no gui");
  g->get_size(p, (uint32_t *)&cx, (uint32_t *)&cy);
  px = calloc(cx * cy, 4);
  if (!hook((BYTE *)m, GetModuleHandleA("gdi32"), "SwapBuffers", swap)) DIE("no SwapBuffers import");
  lacks = argc > 3 ? argv[3] : NULL;
  if (lacks && !hook((BYTE *)m, GetModuleHandleA("opengl32"), "wglGetProcAddress", poor_opengl)) DIE("no wglGetProcAddress import");
  WNDCLASSA c = {.lpfnWndProc = DefWindowProcA, .hInstance = GetModuleHandle(NULL), .lpszClassName = "winhost"};
  RegisterClassA(&c);
  HWND w = CreateWindowA("winhost", d->name, WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN, 0, 0, cx, cy, NULL, NULL, c.hInstance, NULL);
  editor(g, w, argv[2]);
  editor(g, w, argv[2]);
  // A host may unload a plug-in as soon as its editor is closed. A window left behind would then run code that is gone.
  clap_window_t cw = {CLAP_WINDOW_API_WIN32}; cw.win32 = w;
  if (!g->create(p, CLAP_WINDOW_API_WIN32, false) || !g->set_parent(p, &cw)) DIE("third editor");
  g->show(p); pump(200); g->destroy(p);
  printf("%s editor gone as soon as it is closed\n", ok(!GetWindow(w, GW_CHILD))); fflush(stdout);
  p->stop_processing(p); p->deactivate(p); p->destroy(p); e->deinit(); FreeLibrary(m);
  pump(100);
  DestroyWindow(w);
  puts("ok   unloaded"); fflush(stdout);
  return failed;
}
