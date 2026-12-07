// `MDNS`: the board gives itself a name, and the others of its network find it by
// "name.local". In Kislap the name is known to the air of the circuit.
#ifndef KISLAP_ESPMDNS_H
#define KISLAP_ESPMDNS_H

#include "Arduino.h"
#include "IPAddress.h"
#include "WiFi.h"

class MDNSResponder {
  public:
    bool begin(const String &hostName) { return WiFiClass::setHostname(hostName.c_str()); }
    void end() {}
    void setInstanceName(const String &) {}
    bool addService(const char *, const char *, uint16_t) { return true; }
    bool addService(const String &, const String &, uint16_t) { return true; }
    bool addServiceTxt(const char *, const char *, const char *, const char *) { return true; }
    void enableArduino(uint16_t = 3232, bool = false) {}
    void disableArduino() {}
    void enableWorkstation() {}
    void disableWorkstation() {}
    void update() {}
    IPAddress queryHost(const char *host, uint32_t timeout = 2000) {
        (void)timeout;
        IPAddress found;
        String name = String(host) + ".local";
        WiFiClass::hostByName(name.c_str(), found);
        return found;
    }
    IPAddress queryHost(const String &host, uint32_t timeout = 2000) { return queryHost(host.c_str(), timeout); }
    int queryService(const char *, const char *) { return 0; }
};

extern MDNSResponder MDNS;

#endif
