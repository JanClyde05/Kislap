// Packets: UDP. One is put together and sent; one that came is taken and read.
#ifndef KISLAP_NETWORKUDP_H
#define KISLAP_NETWORKUDP_H

#include "Arduino.h"
#include "Udp.h"

class NetworkUDP : public UDP {
  public:
    NetworkUDP() {}
    ~NetworkUDP() { stop(); }
    NetworkUDP(const NetworkUDP &) = delete;
    NetworkUDP &operator=(const NetworkUDP &) = delete;

    uint8_t begin(IPAddress address, uint16_t port);
    uint8_t begin(uint16_t port) override;
    uint8_t beginMulticast(IPAddress address, uint16_t port) override;
    void stop() override;
    int beginMulticastPacket();
    int beginPacket();
    int beginPacket(IPAddress ip, uint16_t port) override;
    int beginPacket(const char *host, uint16_t port) override;
    int endPacket() override;
    size_t write(uint8_t byte) override;
    size_t write(const uint8_t *buffer, size_t size) override;
    void flush() override { clear(); }
    int parsePacket() override;
    int available() override { return left_; }
    int read() override;
    int read(unsigned char *buffer, size_t len) override;
    int read(char *buffer, size_t len) override { return read(reinterpret_cast<unsigned char *>(buffer), len); }
    int peek() override;
    void clear();
    IPAddress remoteIP() override { return from_; }
    uint16_t remotePort() override { return from_port_; }

    using Print::write;

  private:
    int handle_ = 0;
    // The packet being put together: who it is for, and its bytes after six for the address.
    uint8_t *out_ = nullptr;
    size_t out_length_ = 0;
    IPAddress to_;
    uint16_t to_port_ = 0;
    IPAddress group_;
    uint16_t group_port_ = 0;
    // The packet being read: who it is from, and how much of it is left.
    IPAddress from_;
    uint16_t from_port_ = 0;
    int left_ = 0;
};

#endif
