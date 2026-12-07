// `WiFi`, and where the news of the radio comes in.
#include "WiFi.h"

#include <vector>

#include "esp_system.h"
#include "esp_timer.h"
#include "esp_wifi.h"

namespace {

struct Listener {
    wifi_event_id_t id;
    arduino_event_id_t event;
    WiFiEventCb plain;
    WiFiEventFuncCb with_info;
    WiFiEventSysCb whole;
};

std::vector<Listener> *listeners = nullptr;
wifi_event_id_t next_listener = 1;

// What the sketch last asked to join: kept for reconnect() and begin() without a name.
char wanted_ssid[33];
char wanted_pass[65];
bool auto_reconnect = true;
esp_timer_handle_t retry_timer = nullptr;
wifi_ps_type_t power_save = WIFI_PS_MIN_MODEM;
wifi_power_t tx_power = WIFI_POWER_19_5dBm;
char host_name[33];

// The networks the last scan found.
struct Found {
    char ssid[33];
    int8_t rssi;
    uint8_t channel;
    uint8_t auth;
    uint8_t bssid[6];
};
Found *found = nullptr;
int16_t found_count = WIFI_SCAN_FAILED;
uint64_t scan_ready_at = 0;

long radio(long request, long a = 0, long b = 0, const void *data = nullptr, size_t length = 0, void *out = nullptr, size_t room = 0, long *got = nullptr) {
    kislap_radio_start();
    return kislap_radio(request, a, b, data, length, out, room, got);
}

IPAddress address(long request, long which) {
    uint8_t bytes[4] = {0, 0, 0, 0};
    radio(request, which, 0, nullptr, 0, bytes, 4);
    return IPAddress(bytes[0], bytes[1], bytes[2], bytes[3]);
}

String text(long request, long which) {
    char bytes[72];
    long got = 0;
    radio(request, which, 0, nullptr, 0, bytes, sizeof bytes - 1, &got);
    bytes[got < 0 ? 0 : got] = 0;
    return String(bytes);
}

String mac_text(const uint8_t *mac) {
    char said[18];
    snprintf(said, sizeof said, "%02X:%02X:%02X:%02X:%02X:%02X", mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
    return String(said);
}

void join() {
    char both[100];
    size_t first = strlen(wanted_ssid) + 1;
    memcpy(both, wanted_ssid, first);
    size_t second = strlen(wanted_pass) + 1;
    memcpy(both + first, wanted_pass, second);
    radio(KISLAP_WIFI_BEGIN, 0, 0, both, first + second);
}

void retry(void *) {
    if (auto_reconnect && wanted_ssid[0] && WiFi.status() != WL_CONNECTED) {
        join();
    }
}

}  // namespace

// The routines for the news of ESP-NOW, which are in esp_now.cpp when a sketch uses it.
extern "C" void kislap_now_received(const uint8_t *bytes, size_t length) __attribute__((weak));
extern "C" void kislap_now_sent(const uint8_t *bytes, size_t length) __attribute__((weak));

// Run by the chip when its radio has news, whatever the sketch is doing: as the Wi-Fi task
// of the real chip runs beside the sketch.
static void radio_news(void *) {
    static uint8_t bytes[1600];
    for (;;) {
        long got = 0;
        long kind = kislap_radio(KISLAP_RADIO_NEWS, 0, 0, nullptr, 0, bytes, sizeof bytes, &got);
        if (kind <= 0) {
            return;
        }
        size_t length = got < 0 ? 0 : static_cast<size_t>(got);
        switch (kind) {
            case KISLAP_NEWS_WIFI:
                WiFi._news(bytes, length);
                break;
            case KISLAP_NEWS_NOW_RECEIVED:
                if (kislap_now_received) {
                    kislap_now_received(bytes, length);
                }
                break;
            case KISLAP_NEWS_NOW_SENT:
                if (kislap_now_sent) {
                    kislap_now_sent(bytes, length);
                }
                break;
        }
    }
}

extern "C" void kislap_radio_start(void) {
    static bool started = false;
    if (!started) {
        started = true;
        kislap_radio(KISLAP_RADIO_ROUTINE, reinterpret_cast<long>(radio_news), 0, nullptr, 0, nullptr, 0, nullptr);
    }
}

extern "C" void kislap_time_sync(void) __attribute__((weak));

void WiFiClass::_news(const uint8_t *bytes, size_t length) {
    if (length < 4) {
        return;
    }
    arduino_event_t event;
    memset(&event, 0, sizeof event);
    uint32_t id;
    memcpy(&id, bytes, 4);
    event.event_id = static_cast<arduino_event_id_t>(id);
    const uint8_t *more = bytes + 4;
    size_t rest = length - 4;
    switch (event.event_id) {
        case ARDUINO_EVENT_WIFI_STA_CONNECTED: {
            auto &info = event.event_info.wifi_sta_connected;
            if (rest >= 1) {
                info.ssid_len = more[0] > 32 ? 32 : more[0];
                if (rest >= 1u + info.ssid_len) {
                    memcpy(info.ssid, more + 1, info.ssid_len);
                }
            }
            BSSID(info.bssid);
            info.channel = static_cast<uint8_t>(channel());
            info.authmode = wanted_pass[0] ? WIFI_AUTH_WPA2_PSK : WIFI_AUTH_OPEN;
            break;
        }
        case ARDUINO_EVENT_WIFI_STA_GOT_IP:
            if (rest >= 12) {
                memcpy(&event.event_info.got_ip.ip_info.ip.addr, more, 4);
                memcpy(&event.event_info.got_ip.ip_info.netmask.addr, more + 4, 4);
                memcpy(&event.event_info.got_ip.ip_info.gw.addr, more + 8, 4);
                event.event_info.got_ip.ip_changed = true;
            }
            // The hour is fetched as soon as there is a network, when a sketch asked for it.
            if (kislap_time_sync) {
                kislap_time_sync();
            }
            break;
        case ARDUINO_EVENT_WIFI_STA_DISCONNECTED: {
            auto &info = event.event_info.wifi_sta_disconnected;
            info.reason = rest >= 1 ? more[0] : WIFI_REASON_UNSPECIFIED;
            info.ssid_len = static_cast<uint8_t>(strlen(wanted_ssid));
            memcpy(info.ssid, wanted_ssid, info.ssid_len);
            // A network that went away is looked for again, every three seconds.
            if (info.reason == WIFI_REASON_BEACON_TIMEOUT && auto_reconnect && wanted_ssid[0]) {
                if (!retry_timer) {
                    esp_timer_create_args_t made = {};
                    made.callback = retry;
                    made.name = "wifi_retry";
                    esp_timer_create(&made, &retry_timer);
                }
                if (retry_timer && !esp_timer_is_active(retry_timer)) {
                    esp_timer_start_periodic(retry_timer, 3000000);
                }
            }
            break;
        }
        case ARDUINO_EVENT_WIFI_AP_STACONNECTED:
            if (rest >= 6) {
                memcpy(event.event_info.wifi_ap_staconnected.mac, more, 6);
                event.event_info.wifi_ap_staconnected.aid = 1;
            }
            break;
        case ARDUINO_EVENT_WIFI_AP_STADISCONNECTED:
            if (rest >= 6) {
                memcpy(event.event_info.wifi_ap_stadisconnected.mac, more, 6);
                event.event_info.wifi_ap_stadisconnected.aid = 1;
            }
            break;
        case ARDUINO_EVENT_WIFI_AP_STAIPASSIGNED:
            if (rest >= 10) {
                memcpy(event.event_info.wifi_ap_staipassigned.mac, more, 6);
                memcpy(&event.event_info.wifi_ap_staipassigned.ip.addr, more + 6, 4);
            }
            break;
        default:
            break;
    }
    if (event.event_id == ARDUINO_EVENT_WIFI_STA_GOT_IP && retry_timer && esp_timer_is_active(retry_timer)) {
        esp_timer_stop(retry_timer);
    }
    if (!listeners) {
        return;
    }
    // A routine may add or take away routines: the list is gone through by number.
    for (size_t at = 0; at < listeners->size(); ++at) {
        Listener one = (*listeners)[at];
        if (one.event != ARDUINO_EVENT_MAX && one.event != event.event_id) {
            continue;
        }
        if (one.plain) {
            one.plain(event.event_id);
        } else if (one.with_info) {
            one.with_info(event.event_id, event.event_info);
        } else if (one.whole) {
            one.whole(&event);
        }
    }
}

static wifi_event_id_t listen(Listener one) {
    kislap_radio_start();
    if (!listeners) {
        listeners = new std::vector<Listener>();
    }
    one.id = next_listener++;
    listeners->push_back(one);
    return one.id;
}

wifi_event_id_t WiFiClass::onEvent(WiFiEventCb callback, arduino_event_id_t event) {
    return callback ? listen({0, event, callback, nullptr, nullptr}) : 0;
}

wifi_event_id_t WiFiClass::onEvent(WiFiEventFuncCb callback, arduino_event_id_t event) {
    return callback ? listen({0, event, nullptr, callback, nullptr}) : 0;
}

wifi_event_id_t WiFiClass::onEvent(WiFiEventSysCb callback, arduino_event_id_t event) {
    return callback ? listen({0, event, nullptr, nullptr, callback}) : 0;
}

void WiFiClass::removeEvent(WiFiEventCb callback, arduino_event_id_t event) {
    if (!listeners) {
        return;
    }
    for (size_t at = 0; at < listeners->size(); ++at) {
        if ((*listeners)[at].plain == callback && (*listeners)[at].event == event) {
            listeners->erase(listeners->begin() + at);
            return;
        }
    }
}

void WiFiClass::removeEvent(WiFiEventSysCb callback, arduino_event_id_t event) {
    if (!listeners) {
        return;
    }
    for (size_t at = 0; at < listeners->size(); ++at) {
        if ((*listeners)[at].whole == callback && (*listeners)[at].event == event) {
            listeners->erase(listeners->begin() + at);
            return;
        }
    }
}

void WiFiClass::removeEvent(wifi_event_id_t id) {
    if (!listeners) {
        return;
    }
    for (size_t at = 0; at < listeners->size(); ++at) {
        if ((*listeners)[at].id == id) {
            listeners->erase(listeners->begin() + at);
            return;
        }
    }
}

const char *WiFiClass::eventName(arduino_event_id_t id) {
    switch (id) {
        case ARDUINO_EVENT_WIFI_OFF: return "WIFI_OFF";
        case ARDUINO_EVENT_WIFI_READY: return "WIFI_READY";
        case ARDUINO_EVENT_WIFI_SCAN_DONE: return "SCAN_DONE";
        case ARDUINO_EVENT_WIFI_STA_START: return "STA_START";
        case ARDUINO_EVENT_WIFI_STA_STOP: return "STA_STOP";
        case ARDUINO_EVENT_WIFI_STA_CONNECTED: return "STA_CONNECTED";
        case ARDUINO_EVENT_WIFI_STA_DISCONNECTED: return "STA_DISCONNECTED";
        case ARDUINO_EVENT_WIFI_STA_GOT_IP: return "STA_GOT_IP";
        case ARDUINO_EVENT_WIFI_STA_LOST_IP: return "STA_LOST_IP";
        case ARDUINO_EVENT_WIFI_AP_START: return "AP_START";
        case ARDUINO_EVENT_WIFI_AP_STOP: return "AP_STOP";
        case ARDUINO_EVENT_WIFI_AP_STACONNECTED: return "AP_STACONNECTED";
        case ARDUINO_EVENT_WIFI_AP_STADISCONNECTED: return "AP_STADISCONNECTED";
        case ARDUINO_EVENT_WIFI_AP_STAIPASSIGNED: return "AP_STAIPASSIGNED";
        default: return "";
    }
}

const char *WiFiClass::disconnectReasonName(wifi_err_reason_t reason) {
    switch (reason) {
        case WIFI_REASON_UNSPECIFIED: return "UNSPECIFIED";
        case WIFI_REASON_AUTH_EXPIRE: return "AUTH_EXPIRE";
        case WIFI_REASON_AUTH_LEAVE: return "AUTH_LEAVE";
        case WIFI_REASON_ASSOC_EXPIRE: return "ASSOC_EXPIRE";
        case WIFI_REASON_ASSOC_LEAVE: return "ASSOC_LEAVE";
        case WIFI_REASON_4WAY_HANDSHAKE_TIMEOUT: return "4WAY_HANDSHAKE_TIMEOUT";
        case WIFI_REASON_BEACON_TIMEOUT: return "BEACON_TIMEOUT";
        case WIFI_REASON_NO_AP_FOUND: return "NO_AP_FOUND";
        case WIFI_REASON_AUTH_FAIL: return "AUTH_FAIL";
        case WIFI_REASON_ASSOC_FAIL: return "ASSOC_FAIL";
        case WIFI_REASON_HANDSHAKE_TIMEOUT: return "HANDSHAKE_TIMEOUT";
        case WIFI_REASON_CONNECTION_FAIL: return "CONNECTION_FAIL";
        default: return "UNKNOWN";
    }
}

bool WiFiClass::mode(wifi_mode_t mode) {
    long now = radio(KISLAP_WIFI_MODE, mode);
    if (now < 0) {
        log_e("This chip has no Wi-Fi.");
        return false;
    }
    return true;
}

wifi_mode_t WiFiClass::getMode() {
    long mode = radio(KISLAP_WIFI_MODE, 0xff);
    return mode < 0 ? WIFI_MODE_NULL : static_cast<wifi_mode_t>(mode);
}

bool WiFiClass::enableSTA(bool enable) {
    int now = getMode();
    return mode(static_cast<wifi_mode_t>(enable ? (now | WIFI_MODE_STA) : (now & ~WIFI_MODE_STA)));
}

bool WiFiClass::enableAP(bool enable) {
    int now = getMode();
    return mode(static_cast<wifi_mode_t>(enable ? (now | WIFI_MODE_AP) : (now & ~WIFI_MODE_AP)));
}

bool WiFiClass::setSleep(bool enabled) {
    power_save = enabled ? WIFI_PS_MIN_MODEM : WIFI_PS_NONE;
    return true;
}

bool WiFiClass::setSleep(wifi_ps_type_t type) {
    power_save = type;
    return true;
}

wifi_ps_type_t WiFiClass::getSleep() {
    return power_save;
}

bool WiFiClass::setTxPower(wifi_power_t power) {
    tx_power = power;
    return true;
}

wifi_power_t WiFiClass::getTxPower() {
    return tx_power;
}

const char *WiFiClass::getHostname() {
    long got = 0;
    radio(KISLAP_WIFI_INFO, 9, 0, nullptr, 0, host_name, sizeof host_name - 1, &got);
    host_name[got < 0 ? 0 : got] = 0;
    return host_name;
}

bool WiFiClass::setHostname(const char *hostname) {
    return hostname && radio(KISLAP_WIFI_HOSTNAME, 0, 0, hostname, strlen(hostname) + 1) == 0;
}

int WiFiClass::hostByName(const char *hostname, IPAddress &result) {
    uint8_t bytes[4] = {0, 0, 0, 0};
    if (!hostname || radio(KISLAP_NET_RESOLVE, 0, 0, hostname, strlen(hostname) + 1, bytes, 4) != 1) {
        result = IPAddress();
        return 0;
    }
    result = IPAddress(bytes[0], bytes[1], bytes[2], bytes[3]);
    return 1;
}

wl_status_t WiFiClass::begin(const char *ssid, const char *passphrase, int32_t channel, const uint8_t *bssid, bool connect) {
    (void)channel;
    (void)bssid;
    if (!ssid || !*ssid || strlen(ssid) > 32) {
        log_e("SSID too long or missing!");
        return WL_CONNECT_FAILED;
    }
    if (passphrase && strlen(passphrase) > 64) {
        log_e("passphrase too long!");
        return WL_CONNECT_FAILED;
    }
    strncpy(wanted_ssid, ssid, sizeof wanted_ssid - 1);
    strncpy(wanted_pass, passphrase ? passphrase : "", sizeof wanted_pass - 1);
    if (!connect) {
        enableSTA(true);
        return status();
    }
    join();
    return status();
}

wl_status_t WiFiClass::begin() {
    if (!wanted_ssid[0]) {
        enableSTA(true);
        return status();
    }
    join();
    return status();
}

bool WiFiClass::config(IPAddress local_ip, IPAddress gateway, IPAddress subnet, IPAddress dns1, IPAddress dns2) {
    (void)dns2;
    uint8_t bytes[16];
    for (int i = 0; i < 4; ++i) {
        bytes[i] = local_ip[i];
        bytes[4 + i] = gateway[i];
        bytes[8 + i] = subnet[i];
        bytes[12 + i] = dns1[i];
    }
    return radio(KISLAP_WIFI_CONFIG, 0, 0, bytes, sizeof bytes) == 0;
}

bool WiFiClass::config(IPAddress local_ip, IPAddress dns) {
    IPAddress gateway(local_ip[0], local_ip[1], local_ip[2], 1);
    return config(local_ip, gateway, IPAddress(255, 255, 255, 0), dns);
}

bool WiFiClass::setDNS(IPAddress dns1, IPAddress dns2) {
    (void)dns1;
    (void)dns2;
    return true;
}

bool WiFiClass::reconnect() {
    if (!wanted_ssid[0]) {
        return false;
    }
    join();
    return true;
}

bool WiFiClass::disconnect(bool wifioff, bool eraseap, unsigned long timeout) {
    (void)timeout;
    if (retry_timer && esp_timer_is_active(retry_timer)) {
        esp_timer_stop(retry_timer);
    }
    radio(KISLAP_WIFI_DISCONNECT, wifioff ? 1 : 0);
    if (eraseap) {
        wanted_ssid[0] = 0;
        wanted_pass[0] = 0;
    }
    return true;
}

bool WiFiClass::eraseAP() {
    wanted_ssid[0] = 0;
    wanted_pass[0] = 0;
    return true;
}

bool WiFiClass::setAutoReconnect(bool on) {
    auto_reconnect = on;
    return true;
}

bool WiFiClass::getAutoReconnect() {
    return auto_reconnect;
}

uint8_t WiFiClass::waitForConnectResult(unsigned long timeout) {
    if ((getMode() & WIFI_MODE_STA) == 0) {
        return WL_DISCONNECTED;
    }
    unsigned long began = millis();
    while (status() != WL_CONNECTED && status() != WL_NO_SSID_AVAIL && status() != WL_CONNECT_FAILED && millis() - began < timeout) {
        delay(100);
    }
    return status();
}

wl_status_t WiFiClass::status() {
    return static_cast<wl_status_t>(radio(KISLAP_WIFI_STATUS));
}

String WiFiClass::SSID() const {
    return text(KISLAP_WIFI_INFO, 5);
}

String WiFiClass::psk() const {
    return text(KISLAP_WIFI_INFO, 8);
}

uint8_t *WiFiClass::BSSID(uint8_t *bssid) {
    static uint8_t kept[6];
    uint8_t *to = bssid ? bssid : kept;
    memset(to, 0, 6);
    radio(KISLAP_WIFI_INFO, 6, 0, nullptr, 0, to, 6);
    return to;
}

String WiFiClass::BSSIDstr() {
    return mac_text(BSSID());
}

int8_t WiFiClass::RSSI() {
    return static_cast<int8_t>(radio(KISLAP_WIFI_INFO, 4));
}

IPAddress WiFiClass::localIP() {
    return address(KISLAP_WIFI_INFO, 0);
}

uint8_t *WiFiClass::macAddress(uint8_t *mac) {
    if (mac) {
        esp_read_mac(mac, ESP_MAC_WIFI_STA);
    }
    return mac;
}

String WiFiClass::macAddress() {
    uint8_t mac[6];
    esp_read_mac(mac, ESP_MAC_WIFI_STA);
    return mac_text(mac);
}

IPAddress WiFiClass::subnetMask() {
    return address(KISLAP_WIFI_INFO, 2);
}

IPAddress WiFiClass::gatewayIP() {
    return address(KISLAP_WIFI_INFO, 1);
}

IPAddress WiFiClass::dnsIP(uint8_t number) {
    (void)number;
    return address(KISLAP_WIFI_INFO, 3);
}

IPAddress WiFiClass::broadcastIP() {
    IPAddress ip = localIP(), mask = subnetMask();
    return IPAddress(ip[0] | static_cast<uint8_t>(~mask[0]), ip[1] | static_cast<uint8_t>(~mask[1]), ip[2] | static_cast<uint8_t>(~mask[2]), ip[3] | static_cast<uint8_t>(~mask[3]));
}

IPAddress WiFiClass::networkID() {
    IPAddress ip = localIP(), mask = subnetMask();
    return IPAddress(ip[0] & mask[0], ip[1] & mask[1], ip[2] & mask[2], ip[3] & mask[3]);
}

uint8_t WiFiClass::subnetCIDR() {
    IPAddress mask = subnetMask();
    uint8_t bits = 0;
    for (int i = 0; i < 4; ++i) {
        for (uint8_t byte = mask[i]; byte & 0x80; byte <<= 1) {
            ++bits;
        }
    }
    return bits;
}

int32_t WiFiClass::channel() {
    return static_cast<int32_t>(radio(KISLAP_WIFI_INFO, 7));
}

int16_t WiFiClass::scanNetworks(bool async, bool show_hidden, bool passive, uint32_t max_ms_per_chan, uint8_t channel, const char *ssid, const uint8_t *bssid) {
    (void)show_hidden;
    (void)passive;
    (void)channel;
    (void)ssid;
    (void)bssid;
    enableSTA(true);
    scanDelete();
    static uint8_t bytes[1024];
    long got = 0;
    long count = radio(KISLAP_WIFI_SCAN, 0, 0, nullptr, 0, bytes, sizeof bytes, &got);
    if (count < 0) {
        found_count = WIFI_SCAN_FAILED;
        return found_count;
    }
    found = static_cast<Found *>(calloc(count ? count : 1, sizeof(Found)));
    if (!found) {
        found_count = WIFI_SCAN_FAILED;
        return found_count;
    }
    long at = 0;
    int16_t read = 0;
    while (read < count && at < got) {
        uint8_t length = bytes[at++];
        if (at + length + 9 > got) {
            break;
        }
        Found &one = found[read++];
        memcpy(one.ssid, bytes + at, length > 32 ? 32 : length);
        at += length;
        one.rssi = static_cast<int8_t>(bytes[at]);
        one.channel = bytes[at + 1];
        one.auth = bytes[at + 2];
        memcpy(one.bssid, bytes + at + 3, 6);
        at += 9;
    }
    // Going over the channels takes as long as it does on the chip: thirteen of them.
    uint32_t takes = (max_ms_per_chan > 500 ? 500 : max_ms_per_chan) * 7;
    if (async) {
        // What was found is kept, and told when the time a scan takes has passed.
        found_count = read;
        scan_ready_at = kislap_micros() + static_cast<uint64_t>(takes) * 1000;
        return WIFI_SCAN_RUNNING;
    }
    delay(takes);
    found_count = read;
    return found_count;
}

int16_t WiFiClass::scanComplete() {
    if (found_count >= 0 && kislap_micros() < scan_ready_at) {
        return WIFI_SCAN_RUNNING;
    }
    return found_count;
}

void WiFiClass::scanDelete() {
    free(found);
    found = nullptr;
    found_count = WIFI_SCAN_FAILED;
    scan_ready_at = 0;
}

static Found *found_at(uint8_t item) {
    return found && found_count > 0 && item < found_count ? &found[item] : nullptr;
}

bool WiFiClass::getNetworkInfo(uint8_t item, String &ssid, uint8_t &encryption, int32_t &rssi, uint8_t *&bssid, int32_t &channel) {
    Found *one = found_at(item);
    if (!one) {
        return false;
    }
    ssid = one->ssid;
    encryption = one->auth;
    rssi = one->rssi;
    bssid = one->bssid;
    channel = one->channel;
    return true;
}

String WiFiClass::SSID(uint8_t item) {
    Found *one = found_at(item);
    return one ? String(one->ssid) : String();
}

wifi_auth_mode_t WiFiClass::encryptionType(uint8_t item) {
    Found *one = found_at(item);
    return one ? static_cast<wifi_auth_mode_t>(one->auth) : WIFI_AUTH_OPEN;
}

int32_t WiFiClass::RSSI(uint8_t item) {
    Found *one = found_at(item);
    return one ? one->rssi : 0;
}

uint8_t *WiFiClass::BSSID(uint8_t item, uint8_t *bssid) {
    Found *one = found_at(item);
    if (!one) {
        return nullptr;
    }
    if (bssid) {
        memcpy(bssid, one->bssid, 6);
        return bssid;
    }
    return one->bssid;
}

String WiFiClass::BSSIDstr(uint8_t item) {
    Found *one = found_at(item);
    return one ? mac_text(one->bssid) : String();
}

int32_t WiFiClass::channel(uint8_t item) {
    Found *one = found_at(item);
    return one ? one->channel : 0;
}

bool WiFiClass::softAP(const char *ssid, const char *passphrase, int channel, int ssid_hidden, int max_connection, bool ftm_responder) {
    (void)max_connection;
    (void)ftm_responder;
    if (!ssid || !*ssid) {
        log_e("SSID missing!");
        return false;
    }
    if (passphrase && *passphrase && strlen(passphrase) < 8) {
        log_e("passphrase too short!");
        return false;
    }
    char both[100];
    size_t first = strlen(ssid) + 1;
    if (first > 33) {
        return false;
    }
    memcpy(both, ssid, first);
    const char *word = passphrase ? passphrase : "";
    size_t second = strlen(word) + 1;
    if (second > 65) {
        return false;
    }
    memcpy(both + first, word, second);
    return radio(KISLAP_WIFI_AP_BEGIN, channel, ssid_hidden ? 1 : 0, both, first + second) == 1;
}

bool WiFiClass::softAPConfig(IPAddress local_ip, IPAddress gateway, IPAddress subnet, IPAddress dhcp_lease_start, IPAddress dns) {
    (void)gateway;
    (void)subnet;
    (void)dhcp_lease_start;
    (void)dns;
    if (local_ip != IPAddress(192, 168, 4, 1)) {
        // Said once, plainly: this is a limit of Kislap, not of the chip.
        Serial.println("Kislap: a network a board makes is always at 192.168.4.1 here. softAPConfig() was heard and left out.");
    }
    return true;
}

bool WiFiClass::softAPdisconnect(bool wifioff) {
    radio(KISLAP_WIFI_AP_END, wifioff ? 1 : 0);
    return true;
}

uint8_t WiFiClass::softAPgetStationNum() {
    long count = radio(KISLAP_WIFI_AP_INFO, 1);
    return count < 0 ? 0 : static_cast<uint8_t>(count);
}

String WiFiClass::softAPSSID() const {
    return text(KISLAP_WIFI_AP_INFO, 2);
}

IPAddress WiFiClass::softAPIP() {
    return address(KISLAP_WIFI_AP_INFO, 0);
}

IPAddress WiFiClass::softAPBroadcastIP() {
    IPAddress ip = softAPIP();
    return IPAddress(ip[0], ip[1], ip[2], 255);
}

IPAddress WiFiClass::softAPNetworkID() {
    IPAddress ip = softAPIP();
    return IPAddress(ip[0], ip[1], ip[2], 0);
}

IPAddress WiFiClass::softAPSubnetMask() {
    return IPAddress(255, 255, 255, 0);
}

uint8_t *WiFiClass::softAPmacAddress(uint8_t *mac) {
    if (mac) {
        esp_read_mac(mac, ESP_MAC_WIFI_SOFTAP);
    }
    return mac;
}

String WiFiClass::softAPmacAddress() {
    uint8_t mac[6];
    esp_read_mac(mac, ESP_MAC_WIFI_SOFTAP);
    return mac_text(mac);
}

void WiFiClass::printDiag(Print &to) {
    static const char *modes[] = {"NULL", "STA", "AP", "STA+AP"};
    to.print("Mode: ");
    to.println(modes[getMode() & 3]);
    to.print("Channel: ");
    to.println(channel());
    to.print("SSID (");
    to.print(SSID().length());
    to.print("): ");
    to.println(SSID());
    to.print("Passphrase (");
    to.print(psk().length());
    to.print("): ");
    to.println(psk());
    to.print("BSSID set: ");
    to.println(0);
}

WiFiClass WiFi;

// What sketches ask of Espressif's framework past the class.
extern "C" {

esp_err_t esp_wifi_set_channel(uint8_t primary, wifi_second_chan_t second) {
    (void)primary;
    (void)second;
    return ESP_OK;
}

esp_err_t esp_wifi_get_channel(uint8_t *primary, wifi_second_chan_t *second) {
    if (primary) {
        *primary = static_cast<uint8_t>(WiFi.channel());
    }
    if (second) {
        *second = WIFI_SECOND_CHAN_NONE;
    }
    return ESP_OK;
}

esp_err_t esp_wifi_get_mac(wifi_interface_t ifx, uint8_t mac[6]) {
    return esp_read_mac(mac, ifx == WIFI_IF_AP ? ESP_MAC_WIFI_SOFTAP : ESP_MAC_WIFI_STA);
}

esp_err_t esp_wifi_set_mac(wifi_interface_t ifx, const uint8_t mac[6]) {
    (void)ifx;
    (void)mac;
    return ESP_ERR_NOT_SUPPORTED;
}

esp_err_t esp_wifi_set_ps(wifi_ps_type_t type) {
    power_save = type;
    return ESP_OK;
}

esp_err_t esp_wifi_get_ps(wifi_ps_type_t *type) {
    if (type) {
        *type = power_save;
    }
    return ESP_OK;
}

esp_err_t esp_wifi_set_mode(wifi_mode_t mode) {
    return WiFiClass::mode(mode) ? ESP_OK : ESP_FAIL;
}

esp_err_t esp_wifi_get_mode(wifi_mode_t *mode) {
    if (mode) {
        *mode = WiFiClass::getMode();
    }
    return ESP_OK;
}

esp_err_t esp_wifi_start(void) {
    return ESP_OK;
}

esp_err_t esp_wifi_stop(void) {
    return WiFiClass::mode(WIFI_MODE_NULL) ? ESP_OK : ESP_FAIL;
}

esp_err_t esp_wifi_set_protocol(wifi_interface_t ifx, uint8_t protocols) {
    (void)ifx;
    (void)protocols;
    return ESP_OK;
}

esp_err_t esp_wifi_set_promiscuous(bool on) {
    (void)on;
    return ESP_OK;
}

esp_err_t esp_wifi_set_max_tx_power(int8_t power) {
    (void)power;
    return ESP_OK;
}

esp_err_t esp_wifi_config_espnow_rate(wifi_interface_t ifx, wifi_phy_rate_t rate) {
    (void)ifx;
    (void)rate;
    return ESP_OK;
}

}  // extern "C"
