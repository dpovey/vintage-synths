// The installer runs this before anything else. mac.sh puts arm64 or x86_64 in place of MADE_FOR.
// The Intel files work on Apple silicon only in programs that run under Rosetta, so there it warns and lets you go on.
function fits() {
  var silicon = system.sysctl('hw.optional.arm64') == 1;
  if (silicon == ('MADE_FOR' == 'arm64')) return true;
  my.result.type = silicon ? 'Warn' : 'Fatal';
  my.result.title = silicon ? 'This is the installer for Intel Macs' : 'This is the installer for Apple silicon';
  my.result.message = silicon
    ? 'Your Mac has Apple silicon. Download the one whose name ends in "apple-silicon" instead. Go on with this one only if your music software runs under Rosetta.'
    : 'Your Mac has an Intel processor. Download the installer whose name ends in "intel".';
  return false;
}
