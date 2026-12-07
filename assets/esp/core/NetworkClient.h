// A stream to a server, or the stream a server was given when somebody came: TCP.
#ifndef KISLAP_NETWORKCLIENT_H
#define KISLAP_NETWORKCLIENT_H

#include "Arduino.h"
#include "Client.h"

// What the copies of one client share: the stream itself, and what has been read ahead.
struct KislapStream;

class ESPLwIPClient : public Client {
  public:
    virtual void setConnectionTimeout(uint32_t milliseconds) = 0;
    using Client::connect;
    virtual int connect(IPAddress ip, uint16_t port, int32_t timeout) = 0;
    virtual int connect(const char *host, uint16_t port, int32_t timeout) = 0;
};

class NetworkClient : public ESPLwIPClient {
  public:
    NetworkClient();
    // For a server: the stream of who came.
    explicit NetworkClient(int handle);
    NetworkClient(const NetworkClient &other);
    NetworkClient(NetworkClient &&other) noexcept;
    NetworkClient &operator=(const NetworkClient &other);
    NetworkClient &operator=(NetworkClient &&other) noexcept;
    ~NetworkClient();

    int connect(IPAddress ip, uint16_t port) override;
    int connect(IPAddress ip, uint16_t port, int32_t timeout_ms) override;
    int connect(const char *host, uint16_t port) override;
    int connect(const char *host, uint16_t port, int32_t timeout_ms) override;
    size_t write(uint8_t data) override;
    size_t write(const uint8_t *buf, size_t size) override;
    size_t write_P(PGM_P buf, size_t size) { return write(reinterpret_cast<const uint8_t *>(buf), size); }
    size_t write(Stream &stream);
    void flush() override {}
    int available() override;
    int read() override;
    int read(uint8_t *buf, size_t size) override;
    size_t readBytes(char *buffer, size_t length) override;
    size_t readBytes(uint8_t *buffer, size_t length) override { return readBytes(reinterpret_cast<char *>(buffer), length); }
    int peek() override;
    void clear();
    void stop() override;
    uint8_t connected() override;
    operator bool() override { return connected(); }
    bool operator==(const bool value) { return bool() == value; }
    bool operator!=(const bool value) { return bool() != value; }
    bool operator==(const NetworkClient &other) { return stream_ == other.stream_; }
    bool operator!=(const NetworkClient &other) { return stream_ != other.stream_; }

    int fd() const;
    void setConnectionTimeout(uint32_t milliseconds) override { connect_timeout_ = milliseconds; }
    int setNoDelay(bool) { return 0; }
    bool getNoDelay() { return true; }
    int setSocketOption(int, char *, size_t) { return 0; }
    int setOption(int, int *) { return 0; }
    int getOption(int, int *) { return 0; }
    void setSSE(bool) {}
    bool isSSE() { return false; }
    IPAddress remoteIP() const;
    uint16_t remotePort() const;
    IPAddress localIP() const;
    uint16_t localPort() const;

    using Print::write;

  private:
    KislapStream *stream_ = nullptr;
    uint32_t connect_timeout_ = 3000;

    void take(KislapStream *stream);
    void let_go();
    int open(const void *who, size_t length, uint16_t port, int32_t timeout);
};

#endif
