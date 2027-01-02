/// The synth that this is built for.
pub fn halves() -> synth_plugin::apart::Halves {
    #[cfg(feature = "organh55")]
    return organh55::APART;
    #[cfg(feature = "organvo66")]
    return organvo66::APART;
    #[cfg(feature = "drumk66")]
    return drumk66::APART;
    #[cfg(feature = "monom70")]
    return monom70::APART;
    #[cfg(feature = "deske71")]
    return deske71::APART;
    #[cfg(feature = "gride71")]
    return gride71::APART;
    #[cfg(feature = "monoob74")]
    return monoob74::APART;
    #[cfg(feature = "stringa74")]
    return stringa74::APART;
    #[cfg(feature = "wireom75")]
    return wireom75::APART;
    #[cfg(feature = "twiny77")]
    return twiny77::APART;
    #[cfg(feature = "duoa78")]
    return duoa78::APART;
    #[cfg(feature = "monok78")]
    return monok78::APART;
    #[cfg(feature = "polys78")]
    return polys78::APART;
    #[cfg(feature = "quadr78")]
    return quadr78::APART;
    #[cfg(feature = "drumk79")]
    return drumk79::APART;
    #[cfg(feature = "drumob80")]
    return drumob80::APART;
    #[cfg(feature = "drumr80")]
    return drumr80::APART;
    #[cfg(feature = "octaob80")]
    return octaob80::APART;
    #[cfg(feature = "octar81")]
    return octar81::APART;
    #[cfg(feature = "bassr81")]
    return bassr81::APART;
    #[cfg(feature = "drumr81")]
    return drumr81::APART;
    #[cfg(feature = "druml82")]
    return druml82::APART;
    #[cfg(feature = "monor82")]
    return monor82::APART;
    #[cfg(feature = "polyr82")]
    return polyr82::APART;
    #[cfg(feature = "tablep82")]
    return tablep82::APART;
    #[cfg(feature = "digic84")]
    return digic84::APART;
    #[cfg(feature = "digiy83")]
    return digiy83::APART;
    #[cfg(feature = "drumr78")]
    return drumr78::APART;
    #[cfg(feature = "drumr83")]
    return drumr83::APART;
    #[cfg(feature = "samplef83")]
    return samplef83::APART;
    #[cfg(feature = "hybridr87")]
    return hybridr87::APART;
    #[cfg(feature = "frankensynth26")]
    return frankensynth26::APART;
    #[allow(unreachable_code)]
    { panic!("built without a synth: web/build.sh") }
}
