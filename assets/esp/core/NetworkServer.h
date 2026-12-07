// A server: it waits on a port, and gives a stream for each one who comes.
#ifndef KISLAP_NETWORKSERVER_H
#define KISLAP_NETWORKSERVER_H

#include "Arduino.h"
#include "IPAddress.h"
#include "NetworkClient.h"
#include "Server.h"

class NetworkServer {
  public:
    NetworkServer(uint16_t port = 80, uint8_t max_clients = 4) : port_(port) { (void)max_clients; }
    NetworkServer(const IPAddress &address, uint16_t port = 80, uint8_t max_clients = 4) : port_(port) {
        (void)address;
        (void)max_clients;
    }
    ~NetworkServer() { end(); }

    void listenOnLocalhost() {}
    NetworkClient accept();
    // The older name of accept().
    NetworkClient available() { return accept(); }
    void begin(uint16_t port = 0);
    void begin(uint16_t port, int reuse_enable) {
        (void)reuse_enable;
        begin(port);
    }
    void setNoDelay(bool) {}
    bool getNoDelay() { return true; }
    bool hasClient();
    void end();
    void close() { end(); }
    void stop() { end(); }
    operator bool() { return handle_ > 0; }
    int setTimeout(uint32_t seconds) {
        (void)seconds;
        return 0;
    }
    uint16_t port() const { return port_; }

  private:
    uint16_t port_;
    int handle_ = 0;
};

#endif
