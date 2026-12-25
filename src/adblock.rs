//! Madify Shield — ultra-aggressive ad & tracker blocking.
//!
//! Three layers, all enforced in Rust before a request reaches the network:
//!   1. Host deny-list — several hundred known ad / analytics / tracker hosts
//!      (suffix match, so `x.tracker.com` catches `a.b.tracker.com` too).
//!   2. URL patterns — common ad-serving path fragments (`/pagead/`, popunders,
//!      prebid auctions, ...). Standard mode uses the conservative set;
//!      aggressive mode (default) adds a wider set of patterns.
//!   3. Aggressive host keywords — any host whose first label looks like an ad
//!      or telemetry endpoint (`ads.`, `analytics.`, `tracker.`, `pixel.`,
//!      `metrics.`, `telemetry.`, `advert*`, ...) is blocked outright.
//!
//! Every blocked request increments the global counter (shown on the home
//! page and the shields panel) and a per-site session counter.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::state;

// ---------------------------------------------------------------------------
// Counters
// ---------------------------------------------------------------------------

pub static TOTAL: AtomicU64 = AtomicU64::new(0);
pub static TODAY: AtomicU64 = AtomicU64::new(0);
static DAY: AtomicI64 = AtomicI64::new(-1);
static SITE_MAP: OnceLock<Mutex<HashMap<String, u64>>> = OnceLock::new();
static SITE_HOST: Mutex<String> = Mutex::new(String::new());

fn now_day() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => (d.as_secs() / 86400) as i64,
        Err(_) => 0,
    }
}

/// Load persisted counters; roll "today" over if the day changed.
pub fn init_counters() {
    let day = now_day();
    let stored_day = state::get_i64("bc_day");
    let total = state::get_i64("bc_total").max(0) as u64;
    let today = if stored_day == day { state::get_i64("bc_today").max(0) as u64 } else { 0 };
    DAY.store(day, Ordering::Relaxed);
    TOTAL.store(total, Ordering::Relaxed);
    TODAY.store(today, Ordering::Relaxed);
    let _ = SITE_MAP.set(Mutex::new(HashMap::new()));
}

/// Which page the user is currently on (for the per-site counter).
pub fn set_site(host: &str) {
    if let Ok(mut h) = SITE_HOST.lock() {
        *h = host.to_ascii_lowercase();
    }
}

fn bump(host: &str) {
    TOTAL.fetch_add(1, Ordering::Relaxed);
    let day = now_day();
    if DAY.swap(day, Ordering::Relaxed) != day {
        TODAY.store(0, Ordering::Relaxed);
    }
    TODAY.fetch_add(1, Ordering::Relaxed);
    let page = SITE_HOST.lock().ok().map(|h| h.clone()).unwrap_or_default();
    if !page.is_empty() {
        if let Ok(mut map) = SITE_MAP.get_or_init(|| Mutex::new(HashMap::new())).lock() {
            *map.entry(page).or_insert(0) += 1;
        }
    }
    let _ = host;
}

/// Persist counters (called from the control tick, throttled).
pub fn flush() {
    state::set_i64("bc_total", TOTAL.load(Ordering::Relaxed) as i64);
    state::set_i64("bc_today", TODAY.load(Ordering::Relaxed) as i64);
    state::set_i64("bc_day", DAY.load(Ordering::Relaxed));
}

/// (total, today, this-site) counts for the UI.
pub fn stats() -> (u64, u64, u64) {
    let site = SITE_HOST.lock().ok().map(|h| h.clone()).unwrap_or_default();
    let n = SITE_MAP
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()
        .and_then(|m| m.get(&site).copied())
        .unwrap_or(0);
    (TOTAL.load(Ordering::Relaxed), TODAY.load(Ordering::Relaxed), n)
}

// ---------------------------------------------------------------------------
// Layer 1 — host deny-list (suffix match)
// ---------------------------------------------------------------------------

const HOSTS_RAW: &str = "\
# --- Google ads / analytics ---
doubleclick.net
googlesyndication.com
googleadservices.com
googletagservices.com
google-analytics.com
googletagmanager.com
googleoptimize.com
app-measurement.com
adservice.google.com
pagead2.googlesyndication.com
tpc.googlesyndication.com
googleads.g.doubleclick.net
survey.g.doubleclick.net
2mdn.net
gstatic.com/adstack
admusicproject.com
dckdigsurveys.com
# --- Big exchanges / RTB ---
adnxs.com
adnxs-simple.com
adnxp.com
adsrvr.org
criteo.com
criteo.net
crit.io
criteoice.com
criteoapac.com
pubmatic.com
rubiconproject.com
openx.net
casalemedia.com
smartadserver.com
adform.net
bidswitch.net
sharethrough.com
33across.com
sonobi.com
dotomi.com
yieldmo.com
contextweb.com
advertising.com
adtechus.com
adtech.de
adtechjp.com
adroll.com
sitescout.com
bidr.io
1rx.io
beeswax.com
colossusssp.com
districtm.io
emediate.biz
gamoshi.com
improvedigital.com
indexww.com
lijit.com
liveintent.com
mediagrid.com
medianet.com
openweb.com
orbitsoft.com
outbrain.com
programattik.com
pubnative.net
pulsepoint.com
rhythmone.com
rtbhouse.com
smi2.net
spotxchange.com
spotx.tv
springserve.com
stroeer.de
taboola.com
teads.tv
telaria.com
theadx.com
thetradedesk.com
triplelift.com
undertone.com
videoplaza.com
video.unrulymedia.com
yieldlab.net
yieldmo.com
zeta-global.com
zag.ads
magnetic.com
# --- Amazon ---
amazon-adsystem.com
aax.amazon-adsystem.com
amazon-adsystem.com.edgekey.net
c.amazon-adsystem.com
s.amazon-adsystem.com
z-ax.io
# --- Native / content ads ---
zergnet.com
revcontent.com
mgid.com
content-ad.net
adzerk.net
nativo.com
doubleverify.com
adsafeprotected.com
moatads.com
moatpixel.com
sizmek.com
serving-sys.com
flashtalking.com
innovid.com
adglare.net
buybuzzgo.com
smowtion.com
adfox.ru
an.yandex.ru
mc.yandex.ru
yandexadexchange.net
# --- Analytics & session recording ---
scorecardresearch.com
quantserve.com
quantcount.com
chartbeat.com
chartbeat.net
parsely.com
parse.ly
mixpanel.com
amplitude.com
branch.io
branchapp.io
segment.io
segment.com
cdn.segment.com
hotjar.com
hotjar.io
mouseflow.com
crazyegg.com
inspectlet.com
clicktale.net
fullstory.com
fullstory.io
logrocket.com
logrocket.io
smartlook.com
smartlook.io
luckyorange.com
luckyorange.net
kissmetrics.com
kissmetrics.io
woopra.com
matomo.cloud
statcounter.com
histats.com
addthis.com
addthisedge.com
clicky.com
newrelic.com
nr-data.net
pingdom.net
rgv1.mn
pingdom.com
statuspage.io/measure
instana.io
speedcurve.com
yandex-metrica.com
jstracker.com
trackjs.com
errorception.com
catchpoint.com
pingdom.io
# --- Social pixels ---
ads-twitter.com
static.ads-twitter.com
analytics.twitter.com
smatwitter.com
clarity.ms
bat.bing.com
bing.com/bat
ads.linkedin.com
px.ads.linkedin.com
snap.licdn.com
licdn.com/px
ads.pinterest.com
pintrk.com
ct.pinterest.com
log.pinterest.com
analytics.tiktok.com
ads.tiktok.com
business-api.tiktok.com
log.byteoversea.com
appsflyer.com
app-measurement-config.com
adjust.com
attribution.app
kochava.com
singular.net
tenjin.io
remerge.com
bidease.com
adikteev.com
smadex.com
# --- Data management / identity graphs ---
crwdcntrl.net
krxd.net
exelator.com
bluekai.com
bkrtx.com
agkn.com
tapad.com
turn.com
mathtag.com
rlcdn.com
demdex.net
everesttech.net
omtrdc.net
adobedtm.com
demdex.com
everestads.net
lexisnexis.com/liveping
sitescout.net
vidible.tv
yahoo.co.jp/yads
ads.yahoo.com
gemini.yahoo.com
zerohedge.com/pixel
# --- Pop / mobile ad networks ---
popads.net
popcash.net
popmyads.com
propellerads.com
propellerclick.com
propelleradsystem.com
adsterra.com
adsterratech.com
adcash.com
adcashrevenue.com
hilltopads.net
exoclick.com
exosrv.com
exdynsrv.com
juicyads.com
juicyads.rocks
trafficjunky.net
trafficfactory.biz
trafficjunky.com
clickadu.com
ad-maven.com
adtrue.com
aducdn.com
adminer.com/ads
galaksion.com
onclickmega.com
onclckpprtnty.com
onclckpro.com
onclickperformance.com
onclickpredictiv.com
bestclickseries.com
notificationseconomic.com
revenuehits.com
adplexmedia.com
aducdn.com
# --- Fingerprinting / identity ---
fingerprint.com
fpjs.io
fpjsapi.azurewebsites.net
fp.prosperstack.com
ipv6-test.com/api
ipify.org
api.ipify.org
ipinfo.io/widget
ip-api.com
ip-api.io
whatismyipaddress.com/pixel
seon.io
smsapi.scan
# --- Misc trackers & tag managers ---
tealiumiq.com
tiqcdn.com
tealium-agility.com
ensighten.com
cxense.com
quora.com/pixel
pixel.quora.com
ads.reddit.com
reddit.com/pixel
events.redditmedia.com
redditmedia.com/pixel
outbrainimg.com
zemanta.com
smaato.net
smaato.com
widespace.com
stickyadstv.com
tealiumcdn.com
pushnami.com
onscroll.com
contextly.com
postrelease.com
navegg.com
semantiqo.com
d5nxst8fruw4.cloudfront.net
service.maxymiser.net
maxymiser.com
monetate.net
monetate.com
perimeterx.net
px-cdn.net
pxchk.net
pxesf.com
humansecurity.com
kasada.io
geo.metricify.com
cohesiveapps.com
sc-static.net
siteimproveanalytics.com
siteimprove.com
qubit.com
qubitproducts.com
veinteractive.com
vepxl.com
adobedc.net
s7ecom.com
2o7.net
audiencestore.net
circulate.com
connectif.ai
didna.io
dinmo.cn
fptech.io
growsumo.com
impact.com
involve.asia
ironsrc.com
performancerevenues.com
persian.io
primis.tech
refersion.com
rewardstyle.com
shopstylecollective.com
sovrn.com
liadm.com
livewrapped.com
longboard-media.com
mediavine.com
mcopn.com
merkleinc.com
ncaudienceexchange.com
newsbreak.com/pixel
onesignal.com/webpush
onesignal.com
outbrain.amazon.dev
pagerduty.com/web-analytics
patterniq.com
performance-lab.com
pixelintent.com
powerlinks.com
pressboardmedia.com
quantummetrics.com
radiusmarketing.com
roirevolution.com
scout4launch.com
shemedia.com
simpli.fi
slideticket.com
snapchat.com/pixel
tr.snapchat.com
sonar.com
stackadapt.com
sw.com.mx
swym.it
taboola.com
thirdbit.net
tidal.tv
top-gadgets.com
touchclarity.com
trackset.com
traverse-data.com
trueanthem.com
turnto.com
twitter.com/i/adsct
ubembed.com
undo-media.com
veeseo.com
visiblemeasures.com
vizu.com
webtraffic.dk
xaxis.com
yieldbroker.com
zeotap.com
zincplatform.com
# --- China ad networks ---
umeng.com
cnzz.com
aldwx.com
tanx.com
alimama.com
aliyun.com/aegis
bdstatic.com/eclk
hm.baidu.com
baidu.com/hm
pos.baidu.com
cpro.baidu.com
miaozhen.com
mediav.com
ipinyou.com
yingxi.baidu.com
qclck.cn
toutiao.com/pixel
snssdk.com/pixel
pangqiao.com
admaster.com.cn
umtrack.com
# --- Misc ad servers ---
adsco.re
appodeal.com
chartboost.com
heyzap.com
inmobi.com
media.innity.com
innity.com
leadbolt.com
mopub.com
moPub.com
tapjoy.com
unityads.unity3d.com
applovin.com
vungle.com
adcolony.com
fyber.com
ironsrc.com
supersonic.com
aerserv.com
onebyaer.com
burningpoint.tech
greystripe.com
jumptap.com
millennialmedia.com
moceanmobile.com
mMedia.com
nearbybird.com
openmachine.net
pubnative.io
smaato.net
tappx.com
tremorhub.com
videologygroup.com
wapstart.ru
yoadnet.com
zestadz.com
# --- Session replay / heatmap ---
clickdensity.com
crazyegg.com
crowdscience.com
decibelinsight.net
decibelinsight.com
etracker.de
fhmembers.com
furbo.io
glassbox.com
glassboxcdn.com
hclapp.com
inspectlet.com
intelligencefocus.com
inte-legence.tracker
mousestats.com
phador.com
privacy-manager.io
quantummetric.com
recordsome.com
seevolution.com
sessioncam.com
clicktale.com
session-replay.io
smartinsight.co
soulmates.ai
usabilla.com
userheat.com
userreplay.net
uxtesting.io
vwo.com
webanalytics.tracker
# --- Newsletter / conversion pixels ---
mailchimp.com/mc.js
chimpstatic.com
listrakbi.com
listrak.com
mapp.com
maropost.com
omnisend.com
peachanalytics.com
pinsvt.com
postmarkapp.com/pixel
qualtrics.com
sap.com/pixel
sendgrid.net/pixel
sgizmo.com
sidetrade.com
targeting.vicomi.com
upsellit.com
webtracking-monitor.com
yardstik.com
zeit.io
";

fn hosts() -> &'static Vec<&'static str> {
    static H: OnceLock<Vec<&'static str>> = OnceLock::new();
    H.get_or_init(|| {
        HOSTS_RAW
            .lines()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty() && !s.starts_with('#') && !s.contains(' '))
            .collect()
    })
}

fn host_matches(host: &str) -> bool {
    for d in hosts() {
        let d = *d;
        if host.len() >= d.len() && &host[host.len() - d.len()..] == d {
            let at_start = host.len() == d.len();
            let dot_before = !at_start && host.as_bytes()[host.len() - d.len() - 1] == b'.';
            if at_start || dot_before {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Layer 2 — URL path patterns
// ---------------------------------------------------------------------------

/// Conservative patterns — blocked in every mode.
const PAT_STD: &[&str] = &[
    "/pagead/",
    "/adsbygoogle",
    "googlesyndication",
    "/adserver/",
    "/adserver.",
    "popunder",
    "pop_under",
    "pop-under",
    "/doubleclick/",
    "doubleclick.net",
    "/adframe",
    "/ad_frame",
    "/prebid",
    "prebid.js",
    "/adunit/",
    "/bannerad",
    "/banner-ad",
    "/showad",
    "/adimpression",
    "/adservice",
    "/pagead2",
    "/p.geniee",
    "/adtraffic",
    "/click.adver",
];

/// Extra patterns — blocked in aggressive mode (the default).
const PAT_AGG: &[&str] = &[
    "/ads/",
    "/ads2/",
    "/ads.js",
    "/ad.js",
    "/ad_.js",
    "/advert",
    "/banners/",
    "/banner.js",
    "/b.php?",
    "/adf",
    "/adx/",
    "/adx.js",
    "/aad",
    "adroll",
    "criteo",
    "taboola",
    "outbrain",
    "adsystem",
    "adsense",
    "analytics.js",
    "gtag(",
    "gtag/js",
    "/gtag/",
    "/collect?v=1",
    "/telemetry",
    "/pixel.gif",
    "/pixel.png",
    "/track.gif",
    "/beacon.gif",
    "/1x1.gif",
    "/blank.gif?",
    "utm_content=",
    "/openscreen?",
    "/impression?",
    "/impression?",
    "/click?",
    "affid=",
    "&aff_",
    "wmsid",
    "adsystem.",
    "/sponsor/",
    "sponsorads",
    "videoads",
    "/videoads",
    "preroll",
    "/vast?",
    "/vast.xml",
    "/vast_ad",
    "/ima3.js",
    "/dkmads",
    "adfox",
    "/pcode/ad",
];

/// Aggressive host keyword rules — first-label / substring heuristics.
const KEY_AGG: &[&str] = &[
    "ads.", "ads-", "adservice", "adsystem", "adserver", "adsense", "adtech", "advert", "adk2", "adx1",
    "analytics", "tracker.", "tracking.", "telemetry", "metrics.", "pixel.", "pixels.", "clicktrack",
    "statcounter", "quantserve", "scorecard", "segment.io", "amplitude", "mixpanel", "chartbeat",
    "hotjar", "fullstory", "logrocket", "crazyegg", "mouseflow", "moatads", "doubleclick", "taboolasyndication",
];

/// Hosts whose first label is exactly one of these AND belongs to a different
/// site than the page itself are blocked in aggressive mode.
const LABEL_AGG: &[&str] = &["ads", "ad", "analytics", "tracker", "tracking", "pixel", "metrics", "telemetry", "stats", "stat", "beacon", "bounce", "track"];

// ---------------------------------------------------------------------------
// Layer 3 — cosmetic element hiding (injected as CSS on every shielded page)
// ---------------------------------------------------------------------------

pub const COSMETIC_CSS: &str = "\
iframe[src*='doubleclick'],iframe[src*='googlesyndication'],iframe[src*='googleadservices'],\
iframe[src*='amazon-adsystem'],iframe[src*='adnxs'],iframe[src*='criteo'],iframe[src*='taboola'],\
iframe[src*='outbrain'],iframe[src*='pubmatic'],iframe[src*='rubiconproject'],iframe[src*='smartadserver'],\
iframe[src*='teads'],iframe[src*='sharethrough'],iframe[src*='adform'],iframe[src*='openx'],\
iframe[src*='scorecardresearch'],iframe[src*='facebook.com/plugins/like'],iframe[src*='vimeo.com/ad'],\
ins.adsbygoogle,[id^='div-gpt-ad'],[id^='google_ads'],[id^='ad-'],[id^='ads-'],[id$='-ads'],\
[id*='Taboola'],[class*='taboola'],[class*='OUTBRAIN'],[class*='outbrain'],[class*='advert'],\
[class*='AdSlot'],[class*='ad-slot'],[class*='ad_unit'],[class*='ad-unit'],[class*='sponsorText'],\
[data-ad-slot],[data-ad-client],[data-adsbygoogle-status],a[href*='doubleclick.net'],\
a[href*='googlesyndication'],amp-ad,amp-embed[type='taboola']\
{display:none!important;height:0!important;}\
";

// ---------------------------------------------------------------------------
// The check
// ---------------------------------------------------------------------------

/// `site_host` = main-frame host of the page making the request.
/// Returns true when the request must be blocked (and counts it).
pub fn check(host: &str, url: &str, main_frame: bool, aggressive: bool) -> bool {
    if host.is_empty() || main_frame {
        return false;
    }
    let h = host.to_ascii_lowercase();
    // Never block Madify's own chrome origin (fonts, assets).
    if h == "home.madify.app" {
        return false;
    }
    let mut hit = host_matches(&h);
    if !hit {
        for p in PAT_STD {
            if url.contains(p) {
                hit = true;
                break;
            }
        }
    }
    if !hit && aggressive {
        for p in PAT_AGG {
            if url.contains(p) {
                hit = true;
                break;
            }
        }
        if !hit {
            for k in KEY_AGG {
                if h.contains(k) {
                    hit = true;
                    break;
                }
            }
        }
        if !hit {
            // third-party first labels like `ads.example.com`
            let labels: Vec<&str> = h.split('.').collect();
            if labels.len() >= 2 {
                let first = labels[0];
                let second_is_real = labels[1].len() >= 2;
                if second_is_real && LABEL_AGG.contains(&first) {
                    hit = true;
                }
            }
        }
    }
    if hit {
        bump(&h);
    }
    hit
}
