// `WiFi`: the board joins a network, or makes one, and says how it stands with it.
//
// In Kislap the radio is not silicon. What is asked here goes to the air of the circuit
// (see crates/kislap-esp/src/air.rs): the Wi-Fi of the place answers to any name, the
// boards of a circuit reach each other, and the real network of the computer is reached
// when the user has allowed it.
#ifndef KISLAP_WIFI_H
#define KISLAP_WIFI_H

#include <functional>

#include "Arduino.h"
#include "IPAddress.h"
#include "Print.h"
#include "WiFiType.h"

#include "WiFiClient.h"
#include "WiFiServer.h"
#include "WiFiUdp.h"

typedef void (*WiFiEventCb)(arduino_event_id_t event);
typedef std::function<void(arduino_event_id_t event, arduino_event_info_t info)> WiFiEventFuncCb;
typedef void (*WiFiEventSysCb)(arduino_event_t *event);
typedef size_t wifi_event_id_t;
#define NetworkEventCb WiFiEventCb
#define NetworkEventFuncCb WiFiEventFuncCb
#define NetworkEventSysCb WiFiEventSysCb
typedef size_t network_event_handle_t;

class WiFiClass {
  public:
    // News of the network: a routine is run when it comes.
    wifi_event_id_t onEvent(WiFiEventCb callback, arduino_event_id_t event = ARDUINO_EVENT_MAX);
    wifi_event_id_t onEvent(WiFiEventFuncCb callback, arduino_event_id_t event = ARDUINO_EVENT_MAX);
    wifi_event_id_t onEvent(WiFiEventSysCb callback, arduino_event_id_t event = ARDUINO_EVENT_MAX);
    void removeEvent(WiFiEventCb callback, arduino_event_id_t event = ARDUINO_EVENT_MAX);
    void removeEvent(WiFiEventSysCb callback, arduino_event_id_t event = ARDUINO_EVENT_MAX);
    void removeEvent(wifi_event_id_t id);
    static const char *eventName(arduino_event_id_t id);
    static const char *disconnectReasonName(wifi_err_reason_t reason);

    static bool mode(wifi_mode_t mode);
    static wifi_mode_t getMode();
    bool enableSTA(bool enable);
    bool enableAP(bool enable);
    void persistent(bool) {}
    void enableLongRange(bool) {}
    bool setSleep(bool enabled);
    bool setSleep(wifi_ps_type_t type);
    wifi_ps_type_t getSleep();
    bool setTxPower(wifi_power_t power);
    wifi_power_t getTxPower();
    static const char *getHostname();
    static bool setHostname(const char *hostname);
    static bool hostname(const String &name) { return setHostname(name.c_str()); }
    static int hostByName(const char *hostname, IPAddress &result);
    static void useStaticBuffers(bool) {}

    // As a station: joining a network.
    wl_status_t begin(const char *ssid, const char *passphrase = nullptr, int32_t channel = 0, const uint8_t *bssid = nullptr, bool connect = true);
    wl_status_t begin(const String &ssid, const String &passphrase, int32_t channel = 0, const uint8_t *bssid = nullptr, bool connect = true) {
        return begin(ssid.c_str(), passphrase.c_str(), channel, bssid, connect);
    }
    wl_status_t begin(const String &ssid) { return begin(ssid.c_str()); }
    wl_status_t begin();
    bool config(IPAddress local_ip, IPAddress gateway, IPAddress subnet, IPAddress dns1 = IPAddress(), IPAddress dns2 = IPAddress());
    bool config(IPAddress local_ip, IPAddress dns = IPAddress());
    bool setDNS(IPAddress dns1, IPAddress dns2 = IPAddress());
    bool reconnect();
    bool disconnect(bool wifioff = false, bool eraseap = false, unsigned long timeout = 100);
    bool disconnectAsync(bool wifioff = false, bool eraseap = false) { return disconnect(wifioff, eraseap, 0); }
    bool eraseAP();
    bool isConnected() { return status() == WL_CONNECTED; }
    bool setAutoReconnect(bool on);
    bool getAutoReconnect();
    uint8_t waitForConnectResult(unsigned long timeout = 60000);
    void setMinSecurity(wifi_auth_mode_t) {}
    wl_status_t status();
    String SSID() const;
    String psk() const;
    uint8_t *BSSID(uint8_t *bssid = nullptr);
    String BSSIDstr();
    int8_t RSSI();
    IPAddress localIP();
    uint8_t *macAddress(uint8_t *mac);
    String macAddress();
    IPAddress subnetMask();
    IPAddress gatewayIP();
    IPAddress dnsIP(uint8_t number = 0);
    IPAddress broadcastIP();
    IPAddress networkID();
    uint8_t subnetCIDR();
    int32_t channel();

    // Looking for networks.
    int16_t scanNetworks(bool async = false, bool show_hidden = false, bool passive = false, uint32_t max_ms_per_chan = 300, uint8_t channel = 0, const char *ssid = nullptr, const uint8_t *bssid = nullptr);
    int16_t scanComplete();
    void scanDelete();
    bool getNetworkInfo(uint8_t item, String &ssid, uint8_t &encryption, int32_t &rssi, uint8_t *&bssid, int32_t &channel);
    String SSID(uint8_t item);
    wifi_auth_mode_t encryptionType(uint8_t item);
    int32_t RSSI(uint8_t item);
    uint8_t *BSSID(uint8_t item, uint8_t *bssid = nullptr);
    String BSSIDstr(uint8_t item);
    int32_t channel(uint8_t item);

    // As an access point: making a network.
    bool softAP(const char *ssid, const char *passphrase = nullptr, int channel = 1, int ssid_hidden = 0, int max_connection = 4, bool ftm_responder = false);
    bool softAP(const String &ssid, const String &passphrase = emptyString, int channel = 1, int ssid_hidden = 0, int max_connection = 4, bool ftm_responder = false) {
        return softAP(ssid.c_str(), passphrase.c_str(), channel, ssid_hidden, max_connection, ftm_responder);
    }
    bool softAPConfig(IPAddress local_ip, IPAddress gateway, IPAddress subnet, IPAddress dhcp_lease_start = IPAddress(), IPAddress dns = IPAddress());
    bool softAPdisconnect(bool wifioff = false);
    uint8_t softAPgetStationNum();
    String softAPSSID() const;
    IPAddress softAPIP();
    IPAddress softAPBroadcastIP();
    IPAddress softAPNetworkID();
    IPAddress softAPSubnetMask();
    uint8_t softAPSubnetCIDR() { return 24; }
    const char *softAPgetHostname() { return getHostname(); }
    bool softAPsetHostname(const char *hostname) { return setHostname(hostname); }
    uint8_t *softAPmacAddress(uint8_t *mac);
    String softAPmacAddress();

    void printDiag(Print &to);

    // For the core itself: news as it comes from the chip.
    void _news(const uint8_t *bytes, size_t length);
};

extern WiFiClass WiFi;

#endif
