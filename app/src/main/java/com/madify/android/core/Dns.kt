package com.madify.android.core

import okhttp3.Dns
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.OkHttpClient
import okhttp3.dnsoverhttps.DnsOverHttps
import java.net.InetAddress

data class DnsProvider(val id: String, val name: String, val url: String?, val bootstrap: List<String> = emptyList())

/**
 * Encrypted DNS with 6 providers or your own server, like Settings > DNS in
 * the original Madify. Used by Madify's own network calls (downloads, media,
 * update checks). Web pages follow the system-wide Android Private DNS.
 */
object DnsProviders {

    val list = listOf(
        DnsProvider("system", "System", null),
        DnsProvider("google", "Google", "https://dns.google/dns-query", listOf("8.8.8.8", "8.8.4.4")),
        DnsProvider("cloudflare", "Cloudflare", "https://cloudflare-dns.com/dns-query", listOf("1.1.1.1", "1.0.0.1")),
        DnsProvider("quad9", "Quad9", "https://dns.quad9.net/dns-query", listOf("9.9.9.9", "149.112.112.112")),
        DnsProvider("adguard", "AdGuard", "https://dns.adguard-dns.com/dns-query", listOf("94.140.14.14", "94.140.15.15")),
        DnsProvider("opendns", "OpenDNS", "https://doh.opendns.com/dns-query", listOf("208.67.222.222", "208.67.220.220")),
        DnsProvider("cleanbrowsing", "CleanBrowsing", "https://doh.cleanbrowsing.org/doh/family-filter/",
            listOf("185.228.168.9", "185.228.169.9")),
        DnsProvider("custom", "Custom", null)
    )

    fun byId(id: String): DnsProvider = list.firstOrNull { it.id == id } ?: list.first()

    fun buildDns(provider: DnsProvider, customUrl: String, baseClient: OkHttpClient): Dns {
        val url = if (provider.id == "custom") customUrl.trim() else (provider.url ?: return Dns.SYSTEM)
        if (url.isBlank()) return Dns.SYSTEM
        return try {
            val bootstrap = provider.bootstrap.map { InetAddress.getByName(it) }.toTypedArray()
            DnsOverHttps.Builder()
                .client(baseClient)
                .url(url.toHttpUrl())
                .bootstrapDnsHosts(*bootstrap)
                .build()
        } catch (e: Exception) {
            Dns.SYSTEM
        }
    }

    fun buildClient(provider: DnsProvider, customUrl: String): OkHttpClient {
        val base = OkHttpClient.Builder().build()
        return if (provider.id == "system") base
        else base.newBuilder().dns(buildDns(provider, customUrl, base)).build()
    }
}
