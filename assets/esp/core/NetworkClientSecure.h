// A stream to a server that is encrypted (TLS), as https, wss and mqtts need it.
//
// Kislap's ESP32 cannot encrypt yet. A sketch that names this client compiles, so that a
// library which can use it (such as WebSockets) is at home here; asked to connect, the
// client says why it does not, and the sketch goes on as it does when a server is not
// there. What is inside Kislap (the other boards, the broker) needs no encryption.
#ifndef KISLAP_NETWORKCLIENTSECURE_H
#define KISLAP_NETWORKCLIENTSECURE_H

#include "NetworkClient.h"

class NetworkClientSecure : public NetworkClient {
  public:
    NetworkClientSecure() {}
    explicit NetworkClientSecure(int handle) : NetworkClient(handle) {}

    int connect(IPAddress ip, uint16_t port) override;
    int connect(IPAddress ip, uint16_t port, int32_t timeout_ms) override;
    int connect(const char *host, uint16_t port) override;
    int connect(const char *host, uint16_t port, int32_t timeout_ms) override;
    int connect(IPAddress ip, uint16_t port, const char *ca, const char *certificate, const char *key);
    int connect(const char *host, uint16_t port, const char *ca, const char *certificate, const char *key);
    int connect(IPAddress ip, uint16_t port, const char *identity, const char *key);
    int connect(const char *host, uint16_t port, const char *identity, const char *key);

    // How the server is to be trusted, and who this board says it is.
    void setInsecure() {}
    void setCACert(const char *) {}
    void setCACertBundle(const uint8_t *, size_t = 0) {}
    void setDefaultCACertBundle() {}
    void setCertificate(const char *) {}
    void setPrivateKey(const char *) {}
    void setPreSharedKey(const char *, const char *) {}
    bool loadCACert(Stream &, size_t) { return true; }
    bool loadCertificate(Stream &, size_t) { return true; }
    bool loadPrivateKey(Stream &, size_t) { return true; }
    bool verify(const char *, const char *) { return false; }
    void setHandshakeTimeout(unsigned long) {}
    void setAlpnProtocols(const char **) {}
    int lastError(char *buffer, const size_t size);
    const void *getPeerCertificate() { return nullptr; }
    bool getFingerprintSHA256(uint8_t[32]) { return false; }

  private:
    int refuse(const char *host, uint16_t port);
};

#endif
