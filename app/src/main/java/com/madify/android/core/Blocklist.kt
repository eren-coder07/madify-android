package com.madify.android.core

import android.net.Uri

/**
 * Ad and tracker blocking for common networks, plus the hosts YouTube and
 * Spotify use to serve and measure ads - like the original Madify blocklist.
 */
object Blocklist {

    private val domains = setOf(
        // Google / DoubleClick
        "doubleclick.net", "googlesyndication.com", "googleadservices.com",
        "google-analytics.com", "googletagmanager.com", "googletagservices.com",
        "adservice.google.com", "pagead2.googlesyndication.com", "admob.com",
        "googleoptimize.com", "ads.youtube.com", "s.youtube.com",
        // Big exchange networks
        "adnxs.com", "adsrvr.org", "pubmatic.com", "rubiconproject.com",
        "criteo.com", "criteo.net", "casalemedia.com", "openx.net", "indexww.com",
        "sharethrough.com", "smartadserver.com", "adform.net", "yieldmo.com",
        "gumgum.com", "sovrn.com", "lijit.com", "triplelift.com", "media.net",
        "contextweb.com", "bidswitch.net", "districtm.io", "improvedigital.com",
        "teads.tv", "spotxchange.com", "spotx.tv", "springserve.com",
        // Measurement and data brokers
        "scorecardresearch.com", "quantserve.com", "moatads.com", "moatpixel.com",
        "comscore.com", "nielsen.com", "factortm.com", "amt-project.eu",
        "crwdcntrl.net", "agkn.com", "exelator.com", "bluekai.com", "demdex.net",
        "krxd.net", "rlcdn.com", "tapad.com", "idsync.rlcdn.com", "mathtag.com",
        "yahoo.co.jp", "yadro.ru", "adriver.ru", "aniview.com",
        // Content-recommendation ads
        "taboola.com", "outbrain.com", "revcontent.com", "mgid.com", "zergnet.com",
        "content-ad.net", "adskeeper.com", "servenobid.com", "propellerads.com",
        "propellerclick.com", "ad-maven.com", "onclickalgo.com", "onclickmega.com",
        "onclickperformance.com", "onclickpredictiv.com", "onclickshows.com",
        "boudja.com", "adcash.com", "adcashrevenue.com", "revenuehits.com",
        // Pop / mobile ad networks
        "popads.net", "popcash.net", "popmyads.com", "adcash.com",
        "adcolony.com", "applovin.com", "applovin.net", "ironsrc.com",
        "unityads.unity3d.com", "inmobi.com", "chartboost.com", "vungle.com",
        "mopub.com", "startapp.com", "facebook.net",
        // Social trackers
        "connect.facebook.net", "platform.twitter.com", "analytics.tiktok.com",
        "ads.linkedin.com", "px.ads.linkedin.com", "snap.licdn.com",
        "analytics.pinterest.com", "log.pinterest.com",
        // Analytics
        "hotjar.com", "mixpanel.com", "segment.io", "segment.com", "amplitude.com",
        "fullstory.com", "mouseflow.com", "crazyegg.com", "luckyorange.com",
        "clicky.com", "statcounter.com", "histats.com", "chartbeat.com",
        "parsely.com", "newrelic.com", "nr-data.net", "bugsnag.com",
        // Spotify ads
        "adeventtracker.spotify.com", "ads-fa.spotify.com", "gads.spotify.com",
        "spclient.wg.spotify.com",
        // YouTube ad delivery edges
        "youtube.com/api/stats/ads", "tpc.googlesyndication.com", "pubads.g.doubleclick.net"
    )

    private val patterns = listOf(
        "/pagead/", "/adsbygoogle", "/get_midroll_", "/api/stats/ads",
        "/adserver/", "/ad.js", "/ads.js", "/banner.js", "ad_frame",
        "/adunit/", "ad_unit=", "/ads/ad", "/videoads/", "vast_ad",
        "/popunder", "/interstitial", "&ad_type=", "ad_blocker",
        "prebid.js", "amazon-adsystem.com"
    )

    /** True when the request URL points at a known ad or tracker. */
    fun isBlocked(url: String): Boolean {
        val u = url.lowercase()
        val host = try { Uri.parse(u).host ?: return false } catch (e: Exception) { return false }
        for (d in domains) {
            if (host == d || host.endsWith(".$d")) return true
        }
        // youtube.com/api/stats/ads is a path rule on a host we must not block wholesale
        if (host.endsWith("youtube.com") || host.endsWith("spotify.com")) {
            for (p in patterns) if (u.contains(p)) return true
            return false
        }
        for (p in patterns) if (u.contains(p)) return true
        return false
    }
}
