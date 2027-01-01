// Checks one built plug-in as a CLAP and as a VST3, and prints what a saved project knows it by. No window, no sound.
//   c++ -std=c++17 -O1 -I vendor/clap-wrapper/external/{clap/include,vst3sdk} scripts/formats.cpp -o formats        (also on Windows)
//   formats PLUG-IN            the file inside the bundle
//   formats PLUG-IN --ids      also a line for each parameter
// Each plug-in in the file must have one VST3 class, listed as an instrument or an effect as its CLAP features say, and play the
// same samples in both formats; and an effect whose tail follows its settings must not ask a VST3 host to restart it for that. Exits with 1 if not.
#define INIT_CLASS_IID
#include <pluginterfaces/base/funknown.h>
#include <pluginterfaces/base/ipluginbase.h>
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivstcomponent.h>
#include <pluginterfaces/vst/ivsteditcontroller.h>
#include <pluginterfaces/vst/ivstevents.h>
#include <pluginterfaces/vst/ivsthostapplication.h>
#include <pluginterfaces/vst/ivstparameterchanges.h>
#include <clap/clap.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>
#ifdef _WIN32
#define NOMINMAX   // its max is a macro
#include <windows.h>
#else
#include <dlfcn.h>
#endif

using namespace Steinberg;
using namespace Steinberg::Vst;

static int failed;
template <class... A> static void say(bool good, const char *f, A... a) {
  failed |= !good;
  printf("%s ", good ? "ok  " : "FAIL"); printf(f, a...); puts("");  // NOLINT: every format is a literal
}

static const int BLOCK = 512, BLOCKS = 94;
static const int KEYS[] = {36, 57};
static const float HARD = 0.75f;
using Sound = std::vector<float>;

// buffers for the busses of one direction; what goes in is a tone
struct Busses {
  std::vector<std::vector<Sound>> data;
  std::vector<std::vector<float *>> at;
  void add(int channels, bool in) {
    data.emplace_back(channels, Sound(BLOCK));
    at.emplace_back();
    for (auto &c : data.back()) {
      for (int i = 0; in && i < BLOCK; i++) c[i] = 0.3f * sinf(i * 6.2831853f * 4 / BLOCK);
      at.back().push_back(c.data());
    }
  }
  void keep(Sound &to) { for (auto &bus : data) for (auto &c : bus) to.insert(to.end(), c.begin(), c.end()); }
};

// ---- CLAP
static const void *no_ext(const clap_host_t *, const char *) { return nullptr; }
static void nothing(const clap_host_t *) {}
static const clap_host_t HOST = {CLAP_VERSION_INIT, nullptr, "formats", "Dpvy", "", "1", no_ext, nothing, nothing, nothing};
static clap_event_note_t notes[2];
static uint32_t ev_n(const clap_input_events_t *l) { return *(int *)l->ctx; }
static const clap_event_header_t *ev_get(const clap_input_events_t *, uint32_t i) { return &notes[i].header; }
static bool ev_push(const clap_output_events_t *, const clap_event_header_t *) { return true; }

static bool as_clap(const clap_plugin_t *p, Sound &sound) {
  Busses in, out;
  std::vector<clap_audio_buffer_t> bin, bout;
  auto ports = (const clap_plugin_audio_ports_t *)p->get_extension(p, CLAP_EXT_AUDIO_PORTS);
  if (!ports || !p->activate(p, 48000, 32, BLOCK) || !p->start_processing(p)) return false;
  for (bool way : {true, false})
    for (uint32_t i = 0; i < ports->count(p, way); i++) {
      clap_audio_port_info_t info;
      ports->get(p, i, way, &info);
      (way ? in : out).add(info.channel_count, way);
    }
  for (auto &b : in.at) bin.push_back({b.data(), nullptr, (uint32_t)b.size(), 0, 0});
  for (auto &b : out.at) bout.push_back({b.data(), nullptr, (uint32_t)b.size(), 0, 0});
  for (int i = 0; i < 2; i++) notes[i] = {{sizeof notes[i], 0, CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_NOTE_ON, 0}, i, 0, 0, (int16_t)KEYS[i], HARD};
  auto keys = (const clap_plugin_note_ports_t *)p->get_extension(p, CLAP_EXT_NOTE_PORTS);
  int n = keys && keys->count(p, true) ? 2 : 0;
  clap_input_events_t ie = {&n, ev_n, ev_get};
  clap_output_events_t oe = {nullptr, ev_push};
  for (int b = 0; b < BLOCKS; b++, n = 0) {
    clap_process_t pr = {-1, (uint32_t)BLOCK, nullptr, bin.data(), bout.data(), (uint32_t)bin.size(), (uint32_t)bout.size(), &ie, &oe};
    if (p->process(p, &pr) == CLAP_PROCESS_ERROR) return false;
    out.keep(sound);
  }
  p->stop_processing(p);
  p->deactivate(p);
  return true;
}

// ---- VST3
struct Host : IHostApplication {
  tresult PLUGIN_API getName(String128 name) override { name[0] = 'f'; name[1] = 0; return kResultOk; }
  tresult PLUGIN_API createInstance(TUID, TUID, void **o) override { *o = nullptr; return kResultFalse; }
  tresult PLUGIN_API queryInterface(const TUID id, void **o) override {
    if (FUnknownPrivate::iidEqual(id, IHostApplication::iid) || FUnknownPrivate::iidEqual(id, FUnknown::iid)) { *o = this; return kResultOk; }
    *o = nullptr;
    return kNoInterface;
  }
  uint32 PLUGIN_API addRef() override { return 1; }
  uint32 PLUGIN_API release() override { return 1; }
};
struct Notes : IEventList {
  int n = 0;
  int32 PLUGIN_API getEventCount() override { return n; }
  tresult PLUGIN_API getEvent(int32 i, Event &e) override {
    if (i < 0 || i >= n) return kResultFalse;
    e = {};
    e.type = Event::kNoteOnEvent;
    e.noteOn.pitch = KEYS[i]; e.noteOn.velocity = HARD; e.noteOn.noteId = i;
    return kResultOk;
  }
  tresult PLUGIN_API addEvent(Event &) override { return kResultOk; }
  tresult PLUGIN_API queryInterface(const TUID, void **o) override { *o = nullptr; return kNoInterface; }
  uint32 PLUGIN_API addRef() override { return 1; }
  uint32 PLUGIN_API release() override { return 1; }
};

// What a VST3 is asked to do by hand: one parameter, to one value
struct Turn : IParameterChanges, IParamValueQueue {
  ParamID id = 0; ParamValue to = 0;
  int32 PLUGIN_API getParameterCount() override { return 1; }
  IParamValueQueue *PLUGIN_API getParameterData(int32 i) override { return i ? nullptr : this; }
  IParamValueQueue *PLUGIN_API addParameterData(const ParamID &, int32 &) override { return nullptr; }
  ParamID PLUGIN_API getParameterId() override { return id; }
  int32 PLUGIN_API getPointCount() override { return 1; }
  tresult PLUGIN_API getPoint(int32 i, int32 &at, ParamValue &v) override { at = 0; v = to; return i ? kResultFalse : kResultOk; }
  tresult PLUGIN_API addPoint(int32, ParamValue, int32 &) override { return kResultFalse; }
  tresult PLUGIN_API queryInterface(const TUID, void **o) override { *o = nullptr; return kNoInterface; }
  uint32 PLUGIN_API addRef() override { return 1; }
  uint32 PLUGIN_API release() override { return 1; }
};
struct Handler : IComponentHandler {
  int restarts = 0;
  tresult PLUGIN_API beginEdit(ParamID) override { return kResultOk; }
  tresult PLUGIN_API performEdit(ParamID, ParamValue) override { return kResultOk; }
  tresult PLUGIN_API endEdit(ParamID) override { return kResultOk; }
  tresult PLUGIN_API restartComponent(int32 flags) override { restarts += !!(flags & (kReloadComponent | kIoChanged | kLatencyChanged)); return kResultOk; }
  tresult PLUGIN_API queryInterface(const TUID id, void **o) override {
    if (FUnknownPrivate::iidEqual(id, IComponentHandler::iid) || FUnknownPrivate::iidEqual(id, FUnknown::iid)) { *o = this; return kResultOk; }
    *o = nullptr;
    return kNoInterface;
  }
  uint32 PLUGIN_API addRef() override { return 1; }
  uint32 PLUGIN_API release() override { return 1; }
};
struct Tails { uint32 first = 0; int changes = 0, restarts = 0; bool asked = false; };

static bool as_vst3(IPluginFactory *f, const TUID cid, Sound &sound, Tails &tails) {
  static Host host;
  IComponent *c = nullptr;
  if (f->createInstance(cid, IComponent::iid, (void **)&c) != kResultOk || !c || c->initialize(&host) != kResultOk) return false;
  IAudioProcessor *a = nullptr;
  if (c->queryInterface(IAudioProcessor::iid, (void **)&a) != kResultOk) return false;
  Busses in, out;
  std::vector<AudioBusBuffers> bin, bout;
  for (bool way : {true, false}) {
    int32 dir = way ? kInput : kOutput;
    for (int32 i = 0; i < c->getBusCount(kAudio, dir); i++) {
      BusInfo info;
      c->getBusInfo(kAudio, dir, i, info);
      (way ? in : out).add(info.channelCount, way);
      c->activateBus(kAudio, dir, i, true);
    }
  }
  auto buffers = [](Busses &from, std::vector<AudioBusBuffers> &to) {
    for (auto &b : from.at) { AudioBusBuffers x; x.numChannels = (int32)b.size(); x.channelBuffers32 = b.data(); to.push_back(x); }
  };
  buffers(in, bin); buffers(out, bout);
  bool keys = c->getBusCount(kEvent, kInput) > 0;
  if (keys) c->activateBus(kEvent, kInput, 0, true);
  ProcessSetup setup = {kRealtime, kSample32, BLOCK, 48000};
  if (a->setupProcessing(setup) != kResultOk || c->setActive(true) != kResultOk) return false;
  static Handler handler;
  handler.restarts = 0;
  IEditController *knobs = nullptr;
  if (c->queryInterface(IEditController::iid, (void **)&knobs) != kResultOk || knobs->setComponentHandler(&handler) != kResultOk) return false;
  tails.first = a->getTailSamples();
  a->setProcessing(true);
  Notes ie, oe;
  ie.n = keys ? 2 : 0;
  for (int b = 0; b < BLOCKS; b++, ie.n = 0) {
    ProcessData d;
    d.processMode = kRealtime; d.symbolicSampleSize = kSample32; d.numSamples = BLOCK;
    d.numInputs = (int32)bin.size(); d.numOutputs = (int32)bout.size();
    d.inputs = bin.data(); d.outputs = bout.data(); d.inputEvents = &ie; d.outputEvents = &oe;
    if (a->process(d) != kResultOk) return false;
    out.keep(sound);
  }
  // an effect's parameters, each to one end, to the other and back; a synth's latency may follow a setting, and then a restart is right
  tails.asked = !keys;
  uint32 was = a->getTailSamples();
  for (int32 i = 0; !keys && i < knobs->getParameterCount(); i++) {
    ParameterInfo info;
    knobs->getParameterInfo(i, info);
    for (double to : {1.0, 0.0, info.defaultNormalizedValue}) {
      Turn turn;
      turn.id = info.id; turn.to = to;
      ProcessData d;
      d.processMode = kRealtime; d.symbolicSampleSize = kSample32; d.numSamples = BLOCK;
      d.numInputs = (int32)bin.size(); d.numOutputs = (int32)bout.size();
      d.inputs = bin.data(); d.outputs = bout.data(); d.inputEvents = &ie; d.outputEvents = &oe; d.inputParameterChanges = &turn;
      if (a->process(d) != kResultOk) return false;
      uint32 now = a->getTailSamples();
      tails.changes += now != was;
      was = now;
    }
  }
  tails.restarts = handler.restarts;
  a->setProcessing(false);
  c->setActive(false);
  knobs->setComponentHandler(nullptr);
  knobs->release();
  a->release();
  c->terminate();
  c->release();
  return true;
}

int main(int argc, char **argv) {
  if (argc < 2) { puts("usage: formats PLUG-IN [--ids]"); return 1; }
#ifdef _WIN32
  HMODULE m = LoadLibraryA(argv[1]);
  auto find = [&](const char *n) { return m ? (void *)GetProcAddress(m, n) : nullptr; };
  auto enter = (bool (*)())find("InitDll"); auto leave = (bool (*)())find("ExitDll");
  bool in = enter && enter();
#else
  void *m = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
  if (!m) puts(dlerror());
  auto find = [&](const char *n) { return m ? dlsym(m, n) : nullptr; };
  auto enter = (bool (*)(void *))find("bundleEntry"); auto leave = (bool (*)())find("bundleExit");
  bool in = enter && enter(nullptr);
#endif
  auto entry = (const clap_plugin_entry_t *)find("clap_entry");
  auto get = (IPluginFactory * (PLUGIN_API *)()) find("GetPluginFactory");
  if (!entry || !get || !entry->init(argv[1])) { say(false, "%s has no CLAP or VST3 entry", argv[1]); return 1; }
  // a host may hand over no bundle, so this is not a failure
  (void)in;
  auto clap = (const clap_plugin_factory_t *)entry->get_factory(CLAP_PLUGIN_FACTORY_ID);
  IPluginFactory *factory = get();
  IPluginFactory2 *second = nullptr;
  if (!factory || factory->queryInterface(IPluginFactory2::iid, (void **)&second) != kResultOk) { say(false, "no VST3 factory"); return 1; }
  std::vector<PClassInfo2> classes;
  for (int32 i = 0; i < factory->countClasses(); i++) {
    PClassInfo2 k;
    if (second->getClassInfo2(i, &k) == kResultOk && !strcmp(k.category, kVstAudioEffectClass)) classes.push_back(k);
  }
  uint32_t n = clap->get_plugin_count(clap);
  say(n && classes.size() == n, "%u CLAP, %zu VST3", n, classes.size());
  for (uint32_t i = 0; i < n && i < classes.size(); i++) {
    auto d = clap->get_plugin_descriptor(clap, i);
    auto &k = classes[i];
    std::string uid;
    // as hosts write it: Windows keeps the first eight bytes in another order
    for (unsigned char b : std::vector<unsigned char>(k.cid, k.cid + 16)) { char h[3]; snprintf(h, 3, "%02X", b); uid += h; }
#if COM_COMPATIBLE
    std::string w = uid;
    const int order[] = {3, 2, 1, 0, 5, 4, 7, 6};
    for (int j = 0; j < 8; j++) uid.replace(j * 2, 2, w.substr(order[j] * 2, 2));
#endif
    bool instrument = false;
    for (auto t = d->features; *t; t++) instrument |= !strcmp(*t, CLAP_PLUGIN_FEATURE_INSTRUMENT);
    std::string kind = k.subCategories;
    say(!strcmp(d->name, k.name) && kind.rfind(instrument ? "Instrument" : "Fx", 0) == 0, "%s: VST3 lists %s as %s", d->name, k.name, k.subCategories);
    printf("id   %s clap %s\nid   %s vst3 %s\n", d->name, d->id, d->name, uid.c_str());

    const clap_plugin_t *p = clap->create_plugin(clap, &HOST, d->id);
    if (!p || !p->init(p)) { say(false, "%s: no CLAP", d->name); continue; }
    if (argc > 2) {
      auto params = (const clap_plugin_params_t *)p->get_extension(p, CLAP_EXT_PARAMS);
      for (uint32_t j = 0; params && j < params->count(p); j++) {
        clap_param_info_t info;
        params->get_info(p, j, &info);
        printf("id   %s parameter %u %s\n", d->name, info.id, info.name);
      }
    }
    Sound a, b;
    bool played = as_clap(p, a);
    p->destroy(p);
    say(played, "%s: plays as CLAP", d->name);
    Tails tails;
    say(as_vst3(factory, k.cid, b, tails), "%s: plays as VST3", d->name);
    if (tails.asked) say(!tails.restarts, "%s: as VST3 a tail of %u samples at the start, another after %d turns of a knob, and %d restarts asked for", d->name, tails.first, tails.changes, tails.restarts);
    float peak = 0, apart = 0;
    for (float x : a) peak = std::max(peak, fabsf(x));
    for (size_t j = 0; j < std::min(a.size(), b.size()); j++) apart = std::max(apart, fabsf(a[j] - b[j]));
    say(peak > 0.001f && a.size() == b.size() && apart == 0, "%s: the same in both, peak %.4f, apart by %g, %zu and %zu samples", d->name, peak, apart, a.size(), b.size());
  }
  second->release();
  factory->release();
  entry->deinit();
  if (leave) leave();
  return failed;
}
