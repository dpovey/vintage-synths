// How much stack a built plug-in needs, and whether what a host's thread has is enough. Mac only. No window, no sound.
//   c++ -std=c++17 -O1 -I vendor/clap-wrapper/external/{clap/include,vst3sdk} -framework AudioToolbox -framework CoreFoundation scripts/small_stack.cpp -o small_stack
//   small_stack KB PLUG-IN     a .component, .vst3 or .clap, or a library as cargo leaves it, which is taken as a CLAP
// Each step has a new thread with a stack of KB: the plug-in is made, started at 48 kHz, plays a block, has its state saved and loaded, plays, is stopped and started at 96 kHz, plays,
// and plays a block of a bounce; then it is closed. Prints one line for each plug-in in the file, with the kB that each step took:
//   ok   Drum-R80 as Audio Unit on 512 kB: make 300, start 265, ...
// or FAIL with the step that failed or had no room. Exits with 1 then.
#define INIT_CLASS_IID
#include <pluginterfaces/base/funknown.h>
#include <pluginterfaces/base/ibstream.h>
#include <pluginterfaces/base/ipluginbase.h>
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivstcomponent.h>
#include <pluginterfaces/vst/ivstevents.h>
#include <pluginterfaces/vst/ivsthostapplication.h>
#include <AudioToolbox/AudioToolbox.h>
#include <clap/clap.h>
#include <algorithm>
#include <atomic>
#include <cstring>
#include <dlfcn.h>
#include <functional>
#include <memory>
#include <pthread.h>
#include <signal.h>
#include <string>
#include <sys/mman.h>
#include <unistd.h>
#include <vector>

using namespace Steinberg;
using namespace Steinberg::Vst;

static const int BLOCK = 512, KEY = 36;
static size_t room;
static char *stack_;
static std::string who, line;
static const char *step_ = "";

// What has no room touches the page below its stack
static void no_room(int, siginfo_t *at, void *) {
  char *a = (char *)at->si_addr;
  bool below = a >= stack_ - (16 << 20) && a < stack_;
  dprintf(1, "FAIL %s: %s %s\n", who.c_str(), step_, below ? "had no room" : "crashed");
  _exit(1);
}
static std::atomic<bool> done;
static void *start(void *run) {
  static char own[1 << 16];
  stack_t s = {};
  s.ss_sp = own; s.ss_size = sizeof own;
  sigaltstack(&s, nullptr);
  bool good = (*(std::function<bool()> *)run)();
  done = true;
  return good ? run : nullptr;
}
static const size_t GUARD = 16 << 20;
static const unsigned char UNTOUCHED = 0xA5;
static bool step(const char *name, std::function<bool()> run) {
  step_ = name;
  memset(stack_, UNTOUCHED, room);
  pthread_attr_t a;
  pthread_attr_init(&a);
  pthread_t t;
  void *good = nullptr;
  done = false;
  if (pthread_attr_setstack(&a, stack_, room) || pthread_create(&t, &a, start, &run)) { printf("FAIL %s: no thread\n", who.c_str()); exit(1); }
  // the Audio Units' wrapper waits for what it has given the main thread to do
  while (!done) if (CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.001, false) == kCFRunLoopRunFinished) usleep(200);
  pthread_join(t, &good);
  size_t left = 0;
  while (left < room && (unsigned char)stack_[left] == UNTOUCHED) left++;
  line += std::string(line.empty() ? "" : ", ") + name + " " + std::to_string((room - left + 1023) / 1024);
  if (!good) printf("FAIL %s: can't %s\n", who.c_str(), name);
  return good;
}

// One plug-in, whatever its format
struct Kind {
  virtual ~Kind() = default;
  virtual bool make() = 0;
  virtual bool start(double rate) = 0;
  virtual bool stop() = 0;
  virtual bool play() = 0;
  virtual bool state() = 0;
  virtual bool bounce() = 0;
  virtual bool close() = 0;
};
static bool all(Kind &k) {
  line.clear();
  bool good = step("make", [&] { return k.make(); }) && step("start", [&] { return k.start(48000); }) && step("play", [&] { return k.play(); })
    && step("state", [&] { return k.state(); }) && step("play", [&] { return k.play(); }) && step("stop", [&] { return k.stop(); })
    && step("another rate", [&] { return k.start(96000); }) && step("play", [&] { return k.play(); }) && step("bounce", [&] { return k.bounce(); }) && step("close", [&] { return k.close(); });
  if (good) printf("ok   %s: %s\n", who.c_str(), line.c_str());
  return good;
}

static float sound[2][BLOCK];   // what an effect hears, and where all outputs go

// ---- CLAP
static const void *no_ext(const clap_host_t *, const char *) { return nullptr; }
static void nothing(const clap_host_t *) {}
static const clap_host_t HOST = {CLAP_VERSION_INIT, nullptr, "small stack", "Dpvy", "", "1", no_ext, nothing, nothing, nothing};
static clap_event_note_t note = {{sizeof note, 0, CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_NOTE_ON, 0}, 0, 0, 0, KEY, 0.8};
static uint32_t one(const clap_input_events_t *) { return 1; }
static const clap_event_header_t *the_note(const clap_input_events_t *, uint32_t) { return &note.header; }
static bool taken(const clap_output_events_t *, const clap_event_header_t *) { return true; }
static int64_t keep(const clap_ostream_t *s, const void *b, uint64_t n) { ((std::string *)s->ctx)->append((const char *)b, n); return n; }
static int64_t give(const clap_istream_t *s, void *b, uint64_t n) {
  auto &from = *(std::string *)s->ctx;
  n = std::min<uint64_t>(n, from.size());
  memcpy(b, from.data(), n);
  from.erase(0, n);
  return n;
}
struct Clap : Kind {
  const clap_plugin_factory_t *from; uint32_t which;
  const clap_plugin_t *p = nullptr;
  std::vector<clap_audio_buffer_t> in, out;
  float *at[2] = {sound[0], sound[1]};
  Clap(const clap_plugin_factory_t *f, uint32_t i) : from(f), which(i) {}
  template <class T> const T *ext(const char *id) { return (const T *)p->get_extension(p, id); }
  bool make() override { p = from->create_plugin(from, &HOST, from->get_plugin_descriptor(from, which)->id); return p && p->init(p); }
  bool start(double rate) override {
    auto ports = ext<clap_plugin_audio_ports_t>(CLAP_EXT_AUDIO_PORTS);
    for (bool way : {true, false}) {
      auto &to = way ? in : out;
      to.clear();
      for (uint32_t i = 0; i < ports->count(p, way); i++) {
        clap_audio_port_info_t info;
        ports->get(p, i, way, &info);
        to.push_back({at, nullptr, std::min(info.channel_count, 2u), 0, 0});
      }
    }
    return p->activate(p, rate, 1, BLOCK) && p->start_processing(p);
  }
  bool stop() override { p->stop_processing(p); p->deactivate(p); return true; }
  bool play() override {
    clap_input_events_t ie = {nullptr, one, the_note};
    clap_output_events_t oe = {nullptr, taken};
    clap_process_t x = {-1, BLOCK, nullptr, in.data(), out.data(), (uint32_t)in.size(), (uint32_t)out.size(), &ie, &oe};
    return p->process(p, &x) != CLAP_PROCESS_ERROR;
  }
  bool state() override {
    auto s = ext<clap_plugin_state_t>(CLAP_EXT_STATE);
    std::string kept;
    clap_ostream_t o = {&kept, keep};
    clap_istream_t i = {&kept, give};
    return s && s->save(p, &o) && !kept.empty() && s->load(p, &i);
  }
  bool bounce() override {
    auto r = ext<clap_plugin_render_t>(CLAP_EXT_RENDER);
    return r && r->set(p, CLAP_RENDER_OFFLINE) && play();
  }
  bool close() override { stop(); p->destroy(p); return true; }
};

// ---- VST3
#define ALIVE uint32 PLUGIN_API addRef() override { return 1; } uint32 PLUGIN_API release() override { return 1; }
struct Host : IHostApplication {
  tresult PLUGIN_API getName(String128 name) override { name[0] = 's'; name[1] = 0; return kResultOk; }
  tresult PLUGIN_API createInstance(TUID, TUID, void **o) override { *o = nullptr; return kResultFalse; }
  tresult PLUGIN_API queryInterface(const TUID id, void **o) override {
    if (FUnknownPrivate::iidEqual(id, IHostApplication::iid) || FUnknownPrivate::iidEqual(id, FUnknown::iid)) { *o = this; return kResultOk; }
    *o = nullptr;
    return kNoInterface;
  }
  ALIVE
};
struct Note : IEventList {
  int32 PLUGIN_API getEventCount() override { return 1; }
  tresult PLUGIN_API getEvent(int32, Event &e) override { e = {}; e.type = Event::kNoteOnEvent; e.noteOn.pitch = KEY; e.noteOn.velocity = 0.8f; return kResultOk; }
  tresult PLUGIN_API addEvent(Event &) override { return kResultOk; }
  tresult PLUGIN_API queryInterface(const TUID, void **o) override { *o = nullptr; return kNoInterface; }
  ALIVE
};
struct Kept : IBStream {
  std::string all; size_t at = 0;
  tresult PLUGIN_API read(void *b, int32 n, int32 *got) override {
    n = (int32)std::min<size_t>(n, all.size() - at);
    memcpy(b, all.data() + at, n); at += n;
    if (got) *got = n;
    return kResultOk;
  }
  tresult PLUGIN_API write(void *b, int32 n, int32 *got) override { all.append((char *)b, n); at = all.size(); if (got) *got = n; return kResultOk; }
  tresult PLUGIN_API seek(int64 to, int32 how, int64 *now) override {
    to += how == kIBSeekSet ? 0 : how == kIBSeekCur ? (int64)at : (int64)all.size();
    at = (size_t)std::clamp<int64>(to, 0, all.size());
    if (now) *now = at;
    return kResultOk;
  }
  tresult PLUGIN_API tell(int64 *now) override { *now = at; return kResultOk; }
  tresult PLUGIN_API queryInterface(const TUID, void **o) override { *o = nullptr; return kNoInterface; }
  ALIVE
};
struct Vst3 : Kind {
  IPluginFactory *from; TUID id;
  IComponent *c = nullptr; IAudioProcessor *a = nullptr;
  std::vector<AudioBusBuffers> in, out;
  float *at[2] = {sound[0], sound[1]};
  double rate = 0;
  int32 mode = kRealtime;
  Vst3(IPluginFactory *f, const TUID i) : from(f) { memcpy(id, i, sizeof id); }
  bool make() override {
    static Host host;
    return from->createInstance(id, IComponent::iid, (void **)&c) == kResultOk && c && c->initialize(&host) == kResultOk && c->queryInterface(IAudioProcessor::iid, (void **)&a) == kResultOk;
  }
  bool start(double r) override {
    rate = r;
    for (bool way : {true, false}) {
      auto &to = way ? in : out;
      to.clear();
      for (int32 i = 0; i < c->getBusCount(kAudio, way ? kInput : kOutput); i++) {
        BusInfo info;
        c->getBusInfo(kAudio, way ? kInput : kOutput, i, info);
        c->activateBus(kAudio, way ? kInput : kOutput, i, true);
        AudioBusBuffers b;
        b.numChannels = std::min(info.channelCount, 2); b.channelBuffers32 = at;
        to.push_back(b);
      }
    }
    if (c->getBusCount(kEvent, kInput) > 0) c->activateBus(kEvent, kInput, 0, true);
    ProcessSetup s = {mode, kSample32, BLOCK, rate};
    if (a->setupProcessing(s) != kResultOk || c->setActive(true) != kResultOk) return false;
    a->setProcessing(true);
    return true;
  }
  bool stop() override { a->setProcessing(false); return c->setActive(false) == kResultOk; }
  bool play() override {
    Note note;
    ProcessData d;
    d.processMode = mode; d.symbolicSampleSize = kSample32; d.numSamples = BLOCK;
    d.numInputs = (int32)in.size(); d.numOutputs = (int32)out.size(); d.inputs = in.data(); d.outputs = out.data();
    if (c->getBusCount(kEvent, kInput) > 0) d.inputEvents = &note;
    return a->process(d) == kResultOk;
  }
  bool state() override {
    Kept k;
    if (c->getState(&k) != kResultOk || k.all.empty()) return false;
    k.at = 0;
    return c->setState(&k) == kResultOk;
  }
  bool bounce() override { mode = kOffline; return stop() && start(rate) && play(); }
  bool close() override { stop(); a->release(); c->terminate(); c->release(); return true; }
};

// ---- Audio Unit
static OSStatus hears(void *, AudioUnitRenderActionFlags *, const AudioTimeStamp *, UInt32, UInt32 n, AudioBufferList *b) {
  for (UInt32 c = 0; c < b->mNumberBuffers; c++) memcpy(b->mBuffers[c].mData, sound[c % 2], n * 4);
  return noErr;
}
struct Unit : Kind {
  AudioComponent from; bool plays;
  AudioUnit u = nullptr;
  double at = 0;
  Unit(AudioComponent f, OSType type) : from(f), plays(type != kAudioUnitType_Effect) {}
  bool set(AudioUnitPropertyID id, AudioUnitScope s, UInt32 i, const void *x, UInt32 n) { return !AudioUnitSetProperty(u, id, s, i, x, n); }
  bool make() override { return !AudioComponentInstanceNew(from, &u); }
  bool start(double rate) override {
    UInt32 most = BLOCK;
    if (!set(kAudioUnitProperty_MaximumFramesPerSlice, kAudioUnitScope_Global, 0, &most, sizeof most)) return false;
    for (auto scope : {kAudioUnitScope_Input, kAudioUnitScope_Output}) {
      UInt32 n = 0, z = sizeof n;
      if (AudioUnitGetProperty(u, kAudioUnitProperty_ElementCount, scope, 0, &n, &z)) return false;
      for (UInt32 i = 0; i < n; i++) {
        AudioStreamBasicDescription f = {rate, kAudioFormatLinearPCM, kAudioFormatFlagsNativeFloatPacked | kAudioFormatFlagIsNonInterleaved, 4, 1, 4, 2, 32, 0};
        AURenderCallbackStruct in = {hears, nullptr};
        if (!set(kAudioUnitProperty_StreamFormat, scope, i, &f, sizeof f)) return false;
        if (scope == kAudioUnitScope_Input && !set(kAudioUnitProperty_SetRenderCallback, scope, i, &in, sizeof in)) return false;
      }
    }
    return !AudioUnitInitialize(u);
  }
  bool stop() override { return !AudioUnitUninitialize(u); }
  bool play() override {
    if (plays && MusicDeviceMIDIEvent(u, 0x90, KEY, 100, 0)) return false;
    struct { UInt32 n; AudioBuffer b[2]; } to = {2, {{1, BLOCK * 4, sound[0]}, {1, BLOCK * 4, sound[1]}}};
    AudioTimeStamp t = {};
    t.mFlags = kAudioTimeStampSampleTimeValid; t.mSampleTime = at;
    at += BLOCK;
    AudioUnitRenderActionFlags f = 0;
    return !AudioUnitRender(u, &f, &t, 0, BLOCK, (AudioBufferList *)&to);
  }
  bool state() override {
    CFPropertyListRef s = nullptr;
    UInt32 z = sizeof s;
    if (AudioUnitGetProperty(u, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &s, &z) || !s) return false;
    bool good = set(kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &s, sizeof s);
    CFRelease(s);
    return good;
  }
  bool bounce() override { UInt32 on = 1; return set(kAudioUnitProperty_OfflineRender, kAudioUnitScope_Global, 0, &on, sizeof on) && play(); }
  bool close() override { return stop() && !AudioComponentInstanceDispose(u); }
};
static std::string text(CFTypeRef s) { char b[256] = ""; if (s) CFStringGetCString((CFStringRef)s, b, sizeof b, kCFStringEncodingUTF8); return b; }
static OSType code(CFTypeRef s) { std::string t = text(s) + "    "; return (OSType)(unsigned char)t[0] << 24 | (unsigned char)t[1] << 16 | (unsigned char)t[2] << 8 | (unsigned char)t[3]; }

int main(int argc, char **argv) {
  int kb = argc == 3 ? atoi(argv[1]) : 0;
  if (kb < 64 || kb > 65536) { puts("usage: small_stack KB PLUG-IN, with KB from 64 to 65536"); return 2; }
  room = (size_t)kb << 10;
  std::string path = argv[2];
  while (path.size() > 1 && path.back() == '/') path.pop_back();
  auto name = path.substr(path.find_last_of('/') + 1), end = name.substr(std::min(name.size(), name.find_last_of('.')));
  name = name.substr(0, name.size() - end.size());
  who = name;
  for (int i = 0; i < BLOCK; i++) sound[0][i] = sound[1][i] = i % 120 < 60 ? 0.3f : -0.3f;

  // large frames may step over a single page, so there is much below it that nothing may touch
  char *mem = (char *)mmap(nullptr, GUARD + room, PROT_NONE, MAP_ANON | MAP_PRIVATE, -1, 0);
  stack_ = mem + GUARD;
  if (mem == MAP_FAILED || mprotect(stack_, room, PROT_READ | PROT_WRITE)) { puts("FAIL no memory for a stack"); return 1; }
  struct sigaction s = {};
  s.sa_sigaction = no_room; s.sa_flags = SA_SIGINFO | SA_ONSTACK;
  for (int k : {SIGSEGV, SIGBUS}) sigaction(k, &s, nullptr);

  CFDictionaryRef plist = nullptr;
  std::string exe = path;
  if (end == ".component" || end == ".vst3" || end == ".clap") {
    auto url = CFURLCreateFromFileSystemRepresentation(nullptr, (const UInt8 *)path.data(), path.size(), true);
    plist = CFBundleCopyInfoDictionaryInDirectory(url);
    exe += "/Contents/MacOS/" + (plist ? text(CFDictionaryGetValue(plist, kCFBundleExecutableKey)) : name);
  }
  void *m = dlopen(exe.c_str(), RTLD_NOW | RTLD_LOCAL);
  if (!m) { printf("FAIL %s: %s\n", name.c_str(), dlerror()); return 1; }
  auto title = [&](const std::string &n, const char *as) { who = n + " as " + as + " on " + argv[1] + " kB"; };
  int n = 0;
  bool good = true;
  if (end == ".component") {
    auto list = plist ? (CFArrayRef)CFDictionaryGetValue(plist, CFSTR("AudioComponents")) : nullptr;
    for (CFIndex i = 0; list && i < CFArrayGetCount(list); i++, n++) {
      auto one = (CFDictionaryRef)CFArrayGetValueAtIndex(list, i);
      auto get = [&](const char *k) { auto key = CFStringCreateWithCString(nullptr, k, kCFStringEncodingUTF8); auto v = CFDictionaryGetValue(one, key); CFRelease(key); return v; };
      AudioComponentDescription d = {code(get("type")), code(get("subtype")), code(get("manufacturer")), 0, 0};
      auto make = (AudioComponentFactoryFunction)dlsym(m, text(get("factoryFunction")).c_str());
      title(text(get("name")), "Audio Unit");
      if (!make) { printf("FAIL %s: no factory\n", who.c_str()); good = false; continue; }
      // this file's, and not one of the same kind that is installed
      Unit u(AudioComponentRegister(&d, CFSTR("Dpvy: small stack"), 0x7fffffff, make), d.componentType);
      good &= all(u);
    }
  } else if (end == ".vst3") {
    auto enter = (bool (*)(void *))dlsym(m, "bundleEntry");
    if (enter) enter(nullptr);
    auto get = (IPluginFactory * (PLUGIN_API *)()) dlsym(m, "GetPluginFactory");
    IPluginFactory *f = get ? get() : nullptr;
    for (int32 i = 0; f && i < f->countClasses(); i++) {
      PClassInfo k;
      if (f->getClassInfo(i, &k) != kResultOk || strcmp(k.category, kVstAudioEffectClass)) continue;
      title(k.name, "VST3");
      Vst3 v(f, k.cid);
      good &= all(v);
      n++;
    }
  } else {
    auto entry = (const clap_plugin_entry_t *)dlsym(m, "clap_entry");
    auto f = entry && entry->init(path.c_str()) ? (const clap_plugin_factory_t *)entry->get_factory(CLAP_PLUGIN_FACTORY_ID) : nullptr;
    for (uint32_t i = 0; f && i < f->get_plugin_count(f); i++, n++) {
      title(f->get_plugin_descriptor(f, i)->name, "CLAP");
      Clap c(f, i);
      good &= all(c);
    }
  }
  if (!n) printf("FAIL %s: no plug-in in it\n", name.c_str());
  fflush(stdout);
  // what a plug-in does as the program ends is no matter here
  _exit(n && good ? 0 : 1);
}
