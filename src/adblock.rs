//! Hosts-based ad & tracker blocking (the Madify "shield").
//! A conservative suffix list of common ad/tracker networks — blocks their
//! requests before they reach the network, at zero extra memory per site.

const DENY: &[&str] = &[
    // Google ads / analytics
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "app-measurement.com",
    // Big exchange / RTB
    "adnxs.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "smartadserver.com",
    "adform.net",
    "bidswitch.net",
    "sharethrough.com",
    "33across.com",
    "sonobi.com",
    "dotomi.com",
    "yieldmo.com",
    "contextweb.com",
    "ads.yahoo.com",
    "advertising.com",
    "adtech.de",
    "adroll.com",
    "sitescout.com",
    "bidr.io",
    "teads.tv",
    "moatads.com",
    "adsafeprotected.com",
    // Native / content ads
    "taboola.com",
    "outbrain.com",
    "zergnet.com",
    "revcontent.com",
    "mgid.com",
    "content-ad.net",
    "adzerk.net",
    "buybuzzgo.com",
    // Analytics & session recording
    "scorecardresearch.com",
    "quantserve.com",
    "quantcount.com",
    "chartbeat.com",
    "chartbeat.net",
    "mixpanel.com",
    "amplitude.com",
    "segment.io",
    "segment.com",
    "hotjar.com",
    "hotjar.io",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "inspectlet.com",
    "clicktale.net",
    "luckyorange.com",
    "kissmetrics.com",
    "parsely.com",
    "newrelic.com",
    "nr-data.net",
    "pingdom.net",
    "statcounter.com",
    "histats.com",
    "addthis.com",
    "addthisedge.com",
    "clicky.com",
    "woopra.com",
    // Amazon
    "amazon-adsystem.com",
    "aax.amazon-adsystem.com",
    // Pop / mobile ad networks
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "propellerclick.com",
    "adsterra.com",
    "adsterratech.com",
    "adcash.com",
    "hilltopads.net",
    "exoclick.com",
    "exosrv.com",
    "juicyads.com",
    "trafficjunky.net",
    "trafficfactory.biz",
    // Social pixels
    "ads-twitter.com",
    "static.ads-twitter.com",
    "analytics.twitter.com",
    "microsofttracker.smartadserver.com",
    "clarity.ms",
    "bat.bing.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "snap.licdn.com",
    // Miscellaneous trackers
    "crwdcntrl.net",
    "krxd.net",
    "exelator.com",
    "bluekai.com",
    "bkrtx.com",
    "agkn.com",
    "tapad.com",
    "turn.com",
    "mathtag.com",
    "rlcdn.com",
    "demdex.net",
    "everesttech.net",
    "omtrdc.net",
    "2mdn.net",
    "gstatic.com/adstack",
    "fonts.googleapis.com\\.css$skip",
    "yieldlab.net",
    "improvedigital.com",
    "lijit.com",
    "indexww.com",
    "gumgum.com",
    "undertone.com",
    "sndpcm.com",
    "play.google.com/log",
];

/// True if `host` is (a subdomain of) a denied tracker host.
pub fn blocked(host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    let h = host.to_ascii_lowercase();
    for d in DENY {
        // Ignore placeholder/skip entries
        if d.contains('$') || d.contains('\\') {
            continue;
        }
        if h.len() >= d.len() && &h[h.len() - d.len()..] == *d {
            let at_start = h.len() == d.len();
            let dot_before = !at_start && h.as_bytes()[h.len() - d.len() - 1] == b'.';
            if at_start || dot_before {
                return true;
            }
        }
    }
    false
}
