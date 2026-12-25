package com.madify.android.browser

/**
 * JavaScript snippets injected into pages: ad hiding (Brave-style, plus the
 * YouTube skip logic of the original), darken sites, stop autoplay, and the
 * in-place page translation. Text is sent to Google Translate only when the
 * user translates, exactly like the original Madify.
 */
object Injector {

    private const val HIDE_CSS: String =
        "ytd-ad-slot-renderer,#masthead-ad,ytd-promoted-sparkles-web-renderer," +
        "ytd-display-ad-renderer,ytd-carousel-ad-renderer,ytd-companion-slot-renderer," +
        ".video-ads.ytp-ad-module,iframe[src*='doubleclick'],iframe[src*='googlesyndication']," +
        "[data-testid='ad-slot-container'],[data-testid='sponsor-message']" +
        "{display:none!important;}"

    fun hideAdsJs(host: String?): String {
        val you = host?.contains("youtube.com") == true
        return "(function(){" +
            "var st=document.getElementById('madify-block-css');" +
            "if(!st){st=document.createElement('style');st.id='madify-block-css';" +
            "st.textContent='" + HIDE_CSS + "';document.head.appendChild(st);}" +
            (if (you) {
                "setInterval(function(){" +
                "var b=document.querySelector('.ytp-ad-skip-button-modern,.ytp-ad-skip-button,.ytp-ad-overlay-close-button');" +
                "if(b){b.click();}},800);"
            } else "") +
            "})();"
    }

    val DARKEN_JS: String =
        "(function(){" +
        "if(!document.getElementById('madify-dark')){" +
        "var st=document.createElement('style');st.id='madify-dark';" +
        "st.textContent='html{filter:brightness(0.82) contrast(1.05)!important;}';" +
        "document.head.appendChild(st);}})();"

    val STOP_AUTOPLAY_JS: String =
        "(function(){" +
        "document.querySelectorAll('video,audio').forEach(function(m){" +
        "try{m.pause();}catch(e){}});})();"

    /** 22 target languages, as in the original: page text goes to Google Translate when used. */
    val translateLanguages: List<Pair<String, String>> = listOf(
        "en" to "English", "es" to "Espanol", "fr" to "Francais", "de" to "Deutsch",
        "pt" to "Portugues", "it" to "Italiano", "nl" to "Nederlands", "pl" to "Polski",
        "ru" to "Русский", "uk" to "Українська", "tr" to "Turkce", "fa" to "Farsi",
        "hi" to "हिन्दी", "th" to "ไทย", "ms" to "Melayu", "fil" to "Filipino",
        "zh-CN" to "中文", "ja" to "日本語", "ko" to "한국어", "id" to "Indonesia",
        "vi" to "Tieng Viet", "ar" to "العربية"
    )

    fun translateJs(lang: String): String =
        "(function(){" +
        "if(document.getElementById('madify-gt-root')){return;}" +
        "var r=document.createElement('div');r.id='madify-gt-root';r.style.display='none';" +
        "document.body.appendChild(r);" +
        "window.madifyGtInit=function(){try{" +
        "new google.translate.TranslateElement({pageLanguage:'auto',includedLanguages:'" + lang +
        "',autoDisplay:false,layout:google.translate.TranslateElement.InlineLayout.SIMPLE},'madify-gt-root');" +
        "var combo=document.querySelector('#madify-gt-root select,.goog-te-combo');" +
        "if(combo){combo.value='" + lang + "';combo.dispatchEvent(new Event('change'));}" +
        "}catch(e){}};" +
        "var s=document.createElement('script');" +
        "s.src='https://translate.google.com/translate_a/element.js?cb=madifyGtInit';" +
        "document.head.appendChild(s);})();"
}
