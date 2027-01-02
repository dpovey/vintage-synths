// Works the app's window on Windows, or under Wine, as a player would, and prints one line for each check. Opens no sound device.
// Under Wine on a busy Mac a click or key can go missing: then run it again by itself.
//   x86_64-w64-mingw32-clang -O1 -D_WIN32_WINNT=0x0A00 scripts/winapp.c -o winapp.exe -luser32
//   winapp.exe synth-app.exe FOLDER        an empty place for its settings
//   winapp.exe synth-app.exe FOLDER ID     only whether the window keeps to the screen, as it starts with this synth and goes to the first page
#include <windows.h>
#include <stdio.h>
#include <string.h>

static HANDLE out, process;
// The app quits by itself long before this.
static DWORD WINAPI limit(void *_) { Sleep(90000); puts("FAIL the app never quit"); fflush(stdout); TerminateProcess(process, 1); ExitProcess(1); }
static HWND app; static int failed; static double k;
static const char *ok(int good) { failed |= !good; return good ? "ok  " : "FAIL"; }

static int hurry; // the button comes up with the last step, and not a moment after it
static void click(HWND w, int x, int y, int tox, int toy) {
  POINT a = {x, y}, b = {tox, toy};
  ClientToScreen(w, &a); ClientToScreen(w, &b);
  INPUT i = {INPUT_MOUSE};
  SetCursorPos(a.x, a.y); Sleep(150);
  // somebody else's mouse, or a window on top, would explain a failure
  POINT c; GetCursorPos(&c); HWND under = GetAncestor(WindowFromPoint(c), GA_ROOT);
  if (c.x != a.x || c.y != a.y || under != GetAncestor(w, GA_ROOT) || GetForegroundWindow() != under) {
    char t[64] = ""; GetWindowTextA(under, t, sizeof t);
    printf("     clicking at %ld, %ld: the pointer is at %ld, %ld over \"%s\", %s\n", a.x, a.y, c.x, c.y, t, GetForegroundWindow() == under ? "in front" : "not in front");
  }
  i.mi.dwFlags = MOUSEEVENTF_LEFTDOWN; SendInput(1, &i, sizeof i); Sleep(150);
  for (int s = 1; s <= 10 && (x != tox || y != toy); s++) { SetCursorPos(a.x + (b.x - a.x) * s / 10, a.y + (b.y - a.y) * s / 10); if (s < 10 || !hurry) Sleep(40); }
  i.mi.dwFlags = MOUSEEVENTF_LEFTUP; SendInput(1, &i, sizeof i); Sleep(1200);
}

static BOOL CALLBACK mine(HWND w, LPARAM pid) {
  DWORD p; char t[64]; GetWindowThreadProcessId(w, &p); GetWindowTextA(w, t, sizeof t);
  if (p == pid && IsWindowVisible(w) && !strcmp(t, "Vintage Synths")) app = w;
  return !app;
}

static int on_screen(const char *what) {
  MONITORINFO m = {sizeof m}; GetMonitorInfoA(MonitorFromWindow(app, MONITOR_DEFAULTTONEAREST), &m);
  RECT r, d = m.rcWork; GetWindowRect(app, &r);
  int fits = r.left >= d.left && r.top >= d.top && r.right <= d.right && r.bottom <= d.bottom;
  printf("%s %s on the screen: %ld, %ld to %ld, %ld, where %ld, %ld to %ld, %ld is free\n", ok(fits), what, r.left, r.top, r.right, r.bottom, d.left, d.top, d.right, d.bottom);
  fflush(stdout);
  return fits;
}

// The panel must fill the window under the bar, and be where it is seen. Returns its own window.
static HWND panel(const char *what, SIZE *size) {
  RECT c, r; HWND place, p;
  // a busy computer takes a while to open one
  for (int i = 0; i < 50; i++) { place = GetWindow(app, GW_CHILD); p = place ? GetWindow(place, GW_CHILD) : NULL; if (p) break; Sleep(100); }
  GetClientRect(app, &c);
  if (!p) { printf("%s %s: no panel\n", ok(0), what); return NULL; }
  GetWindowRect(p, &r); MapWindowPoints(NULL, app, (POINT *)&r, 2);
  int bar = (int)(38 * k + 0.5);
  size->cx = r.right - r.left; size->cy = r.bottom - r.top;
  int good = !GetWindow(place, GW_HWNDNEXT) && !r.left && abs(r.top - bar) < 2 && abs(r.right - c.right) < 3 && abs(r.bottom - c.bottom) < 3;
  printf("%s %s: a panel of %ld x %ld at %ld, %ld in a window of %ld x %ld\n", ok(good), what, size->cx, size->cy, r.left, r.top, c.right, c.bottom);
  fflush(stdout);
  return p;
}

// After a drag at the corner: until the panel has another size and keeps it, five seconds at most, as a busy computer is slow to draw it.
static void resized(SIZE was) {
  SIZE last = was;
  for (int i = 0, same = 0; i < 50 && same < 5; i++) {
    HWND place = GetWindow(app, GW_CHILD), p = place ? GetWindow(place, GW_CHILD) : NULL; RECT r;
    Sleep(100);
    if (!p || !GetWindowRect(p, &r)) { same = 0; continue; }
    SIZE now = {r.right - r.left, r.bottom - r.top};
    same = now.cx == last.cx && now.cy == last.cy && (now.cx != was.cx || now.cy != was.cy) ? same + 1 : 0;
    last = now;
  }
}

// Drags the corner out of the window and lets go at once, and back again. Windows then says that the button came up and that the mouse has left almost
// together, and the panel once heard only the second: it kept its size until the mouse came back. Returns how many of the drags took, up to the first that didn't.
static int let_go_outside(int goes) {
  int took = 0;
  for (int i = 0; i < goes && took == i; i++) {
    HWND place = GetWindow(app, GW_CHILD), p = place ? GetWindow(place, GW_CHILD) : NULL; RECT r = {0};
    if (!p || !GetClientRect(p, &r) || !r.right) break;
    SIZE was = {r.right, r.bottom}; int by = was.cx / 8;
    hurry = 1; click(p, was.cx - 6 * k, was.cy - 6 * k, was.cx - 6 * k + by, was.cy - 6 * k + by * was.cy / was.cx); hurry = 0;
    resized(was);
    GetClientRect(p, &r);
    if (r.right > was.cx) took++;
    // one that didn't take does so now
    else { POINT in = {was.cx / 2, 4}; ClientToScreen(p, &in); SetCursorPos(in.x, in.y); Sleep(1500); }
    GetClientRect(p, &r);
    SIZE now = {r.right, r.bottom};
    click(p, now.cx - 6 * k, now.cy - 6 * k, was.cx, was.cy);
    resized(now);
  }
  return took;
}

// Drags the corner inwards, and has Windows take the mouse away with the button still down, as it does when a dialog opens: that is a release too.
static int taken_away(void) {
  HWND place = GetWindow(app, GW_CHILD), p = place ? GetWindow(place, GW_CHILD) : NULL; RECT r = {0};
  if (!p || !GetClientRect(p, &r) || !r.right) return 0;
  SIZE was = {r.right, r.bottom}; POINT a = {was.cx - 6 * k, was.cy - 6 * k}; INPUT i = {INPUT_MOUSE};
  ClientToScreen(p, &a); SetCursorPos(a.x, a.y); Sleep(150);
  i.mi.dwFlags = MOUSEEVENTF_LEFTDOWN; SendInput(1, &i, sizeof i); Sleep(150);
  for (int s = 1; s <= 5; s++) { SetCursorPos(a.x - was.cx / 40 * s, a.y - was.cy / 40 * s); Sleep(40); }
  SendMessageA(p, WM_CANCELMODE, 0, 0);
  resized(was);
  GetClientRect(p, &r);
  i.mi.dwFlags = MOUSEEVENTF_LEFTUP; SendInput(1, &i, sizeof i); Sleep(300);
  int took = r.right < was.cx;
  // one that didn't take may do so now
  GetClientRect(p, &r); SIZE now = {r.right, r.bottom};
  click(p, now.cx - 6 * k, now.cy - 6 * k, was.cx, was.cy);
  resized(now);
  return took;
}

int main(int argc, char **argv) {
  if (argc < 3) { puts("usage: winapp.exe synth-app.exe FOLDER"); return 1; }
  char line[1024], said[4096] = "";
  snprintf(line, sizeof line, "\"%s\" --silent --data \"%s\" --for 60%s%s", argv[1], argv[2], argc > 3 ? " --synth " : "", argc > 3 ? argv[3] : "");
  SECURITY_ATTRIBUTES sa = {sizeof sa, NULL, TRUE}; HANDLE in;
  CreatePipe(&in, &out, &sa, 0); SetHandleInformation(in, HANDLE_FLAG_INHERIT, 0);
  STARTUPINFOA si = {sizeof si}; si.dwFlags = STARTF_USESTDHANDLES; si.hStdOutput = si.hStdError = out;
  PROCESS_INFORMATION pi;
  if (!CreateProcessA(NULL, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { puts("FAIL start"); return 1; }
  CloseHandle(out);
  process = pi.hProcess; CreateThread(NULL, 0, limit, NULL, 0, NULL);
  SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  for (int i = 0; i < 100 && !app; i++) { Sleep(100); EnumWindows(mine, pi.dwProcessId); }
  if (!app) { puts("FAIL no window"); TerminateProcess(pi.hProcess, 1); return 1; }
  k = GetDpiForWindow(app) / 96.0;
  Sleep(2000);
  // a click on a window behind another may do no more than bring it to the front
  for (int i = 0; i < 50 && GetForegroundWindow() != app; i++) { SetForegroundWindow(app); Sleep(100); }
  if (GetForegroundWindow() != app) puts("     the window is not in front");
  Sleep(300);
  SIZE a = {0}, b = {0}; RECT c, first; GetClientRect(app, &first);

  // off the screen, a click would go to something else: on the synths' menu instead of "All synths", which then stays open for ever
  int fits = on_screen("it opens");
  if (fits && argc > 3) { click(app, 50 * k, 19 * k, 50 * k, 19 * k); fits = on_screen("the first page after it"); }
  if (!fits || argc > 3) { TerminateProcess(pi.hProcess, 1); return !fits; }

  // the first page's cards are 200 wide and 184 high, 10 apart, from 18 and about 60 down
  click(app, 160 * k, 160 * k, 160 * k, 160 * k);
  HWND p = panel("the first synth", &a);
  if (p) {
    // the corner that changes the size
    click(p, a.cx - 6 * k, a.cy - 6 * k, a.cx - 6 * k - a.cx / 5, a.cy - 6 * k - a.cy / 5);
    resized(a);
    p = panel("made smaller", &b);
    printf("%s it is smaller\n", ok(b.cx && b.cx < a.cx));
    // outwards, letting go outside the window; then as far as the pointer goes
    click(p, b.cx - 6 * k, b.cy - 6 * k, b.cx - 6 * k + b.cx / 8, b.cy - 6 * k + b.cy / 8);
    resized(b);
    p = panel("made larger", &a);
    printf("%s it is larger\n", ok(a.cx > b.cx));
    int goes = 3, took = let_go_outside(goes);
    printf("%s let go outside the window at once, %d of %d drags took\n", ok(took == goes), took, goes);
    printf("%s let go when the mouse is taken away\n", ok(taken_away()));
    p = panel("after them", &a);
    int high = GetSystemMetrics(SM_CYSCREEN); RECT before; GetWindowRect(app, &before);
    click(p, a.cx - 6 * k, a.cy - 6 * k, a.cx - 6 * k + high, a.cy - 6 * k + high);
    resized(a);
    p = panel("made as large as it goes", &b);
    RECT whole; GetWindowRect(app, &whole);
    printf("%s it is no smaller, and the window fits the screen: %ld high of %d\n", ok(b.cx >= a.cx && whole.bottom - whole.top <= high), whole.bottom - whole.top, high);
    printf("%s the window stays where it was under the drag: %ld, %ld, and before %ld, %ld\n", ok(whole.left == before.left && whole.top == before.top), whole.left, whole.top, before.left, before.top);
    INPUT key = {INPUT_KEYBOARD}; key.ki.wVk = 'A'; key.ki.wScan = 0x1e;
    SendInput(1, &key, sizeof key); Sleep(700); key.ki.dwFlags = KEYEVENTF_KEYUP; SendInput(1, &key, sizeof key);
  }
  click(app, 50 * k, 19 * k, 50 * k, 19 * k);
  GetClientRect(app, &c); RECT r = {0};
  if (p) { GetWindowRect(p, &r); MapWindowPoints(NULL, app, (POINT *)&r, 2); }
  printf("%s the first page again: %ld x %ld, the panel out of sight\n", ok(abs(c.right - first.right) < 3 && abs(c.bottom - first.bottom) < 3 && r.right < 0), c.right, c.bottom);
  click(app, 320 * k, 160 * k, 320 * k, 160 * k);
  HWND q = panel("the second synth", &a);
  // the new panel may be given the number the old one had
  for (int i = 0; i < 50 && p != q && IsWindow(p); i++) Sleep(100);
  on_screen("the second synth");
  printf("%s the first synth's panel has gone%s\n", ok(p && q && (p == q || !IsWindow(p)) && !GetWindow(q, GW_HWNDNEXT)), p && p == q ? ", and the second has its number" : "");
  fflush(stdout);

  DWORD n, code; int len = 0;
  while (len < (int)sizeof said - 1 && ReadFile(in, said + len, sizeof said - 1 - len, &n, NULL) && n) len += n;
  WaitForSingleObject(pi.hProcess, 10000); GetExitCodeProcess(pi.hProcess, &code);
  float peak = 0; sscanf(said, "peak %f", &peak);
  printf("%s it played, and quit with %lu: %s\n", ok(!code && peak > 0.01), code, said);
  return failed;
}
