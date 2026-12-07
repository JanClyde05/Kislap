// `HTTPClient`: asks a web server for a page, or sends it something, and reads the answer.
//
// Written for Kislap after the class of the same name in the Arduino core of Espressif: what
// sketches use of it is here, by the same names. What is not: https (Kislap's ESP32 has no
// TLS yet), and cookies.
#ifndef KISLAP_HTTPCLIENT_H
#define KISLAP_HTTPCLIENT_H

#include <vector>

#include "Arduino.h"
#include "NetworkClient.h"

#define HTTPCLIENT_DEFAULT_TCP_TIMEOUT (5000)

#define HTTPC_ERROR_CONNECTION_REFUSED (-1)
#define HTTPC_ERROR_SEND_HEADER_FAILED (-2)
#define HTTPC_ERROR_SEND_PAYLOAD_FAILED (-3)
#define HTTPC_ERROR_NOT_CONNECTED (-4)
#define HTTPC_ERROR_CONNECTION_LOST (-5)
#define HTTPC_ERROR_NO_STREAM (-6)
#define HTTPC_ERROR_NO_HTTP_SERVER (-7)
#define HTTPC_ERROR_TOO_LESS_RAM (-8)
#define HTTPC_ERROR_ENCODING (-9)
#define HTTPC_ERROR_STREAM_WRITE (-10)
#define HTTPC_ERROR_READ_TIMEOUT (-11)

typedef enum {
    HTTP_CODE_CONTINUE = 100,
    HTTP_CODE_SWITCHING_PROTOCOLS = 101,
    HTTP_CODE_OK = 200,
    HTTP_CODE_CREATED = 201,
    HTTP_CODE_ACCEPTED = 202,
    HTTP_CODE_NO_CONTENT = 204,
    HTTP_CODE_PARTIAL_CONTENT = 206,
    HTTP_CODE_MULTIPLE_CHOICES = 300,
    HTTP_CODE_MOVED_PERMANENTLY = 301,
    HTTP_CODE_FOUND = 302,
    HTTP_CODE_SEE_OTHER = 303,
    HTTP_CODE_NOT_MODIFIED = 304,
    HTTP_CODE_TEMPORARY_REDIRECT = 307,
    HTTP_CODE_PERMANENT_REDIRECT = 308,
    HTTP_CODE_BAD_REQUEST = 400,
    HTTP_CODE_UNAUTHORIZED = 401,
    HTTP_CODE_FORBIDDEN = 403,
    HTTP_CODE_NOT_FOUND = 404,
    HTTP_CODE_METHOD_NOT_ALLOWED = 405,
    HTTP_CODE_REQUEST_TIMEOUT = 408,
    HTTP_CODE_CONFLICT = 409,
    HTTP_CODE_GONE = 410,
    HTTP_CODE_PAYLOAD_TOO_LARGE = 413,
    HTTP_CODE_URI_TOO_LONG = 414,
    HTTP_CODE_TOO_MANY_REQUESTS = 429,
    HTTP_CODE_INTERNAL_SERVER_ERROR = 500,
    HTTP_CODE_NOT_IMPLEMENTED = 501,
    HTTP_CODE_BAD_GATEWAY = 502,
    HTTP_CODE_SERVICE_UNAVAILABLE = 503,
    HTTP_CODE_GATEWAY_TIMEOUT = 504
} t_http_codes;

typedef enum { HTTPC_TE_IDENTITY, HTTPC_TE_CHUNKED } transferEncoding_t;

typedef enum { HTTPC_DISABLE_FOLLOW_REDIRECTS, HTTPC_STRICT_FOLLOW_REDIRECTS, HTTPC_FORCE_FOLLOW_REDIRECTS } followRedirects_t;

class HTTPClient {
  public:
    HTTPClient();
    ~HTTPClient();

    bool begin(NetworkClient &client, String url);
    bool begin(NetworkClient &client, String host, uint16_t port, String uri = "/", bool https = false);
    bool begin(String url);
    bool begin(String host, uint16_t port, String uri = "/");
    bool begin(String url, const char *CAcert);
    bool begin(String host, uint16_t port, String uri, const char *CAcert);

    void end();
    bool connected();

    void setReuse(bool reuse) { reuse_ = reuse; }
    void setUserAgent(const String &userAgent) { user_agent_ = userAgent; }
    void setAcceptEncoding(const String &) {}
    void setAuthorization(const char *user, const char *password);
    void setAuthorization(const char *auth);
    void setAuthorizationType(const char *type);
    void setConnectTimeout(int32_t connectTimeout) { connect_timeout_ = connectTimeout; }
    void setTimeout(uint16_t timeout) { timeout_ = timeout; }
    void setFollowRedirects(followRedirects_t follow) { follow_ = follow; }
    void setRedirectLimit(uint16_t limit) { redirect_limit_ = limit; }
    bool setURL(const String &url);
    void useHTTP10(bool usehttp10 = true) { http10_ = usehttp10; }

    int GET();
    int PATCH(uint8_t *payload, size_t size);
    int PATCH(String payload);
    int POST(uint8_t *payload, size_t size);
    int POST(String payload);
    int PUT(uint8_t *payload, size_t size);
    int PUT(String payload);
    int sendRequest(const char *type, String payload);
    int sendRequest(const char *type, uint8_t *payload = nullptr, size_t size = 0);
    int sendRequest(const char *type, Stream *stream, size_t size = 0);

    void addHeader(const String &name, const String &value, bool first = false, bool replace = true);
    void collectAllHeaders(bool collectAll = true) { collect_all_ = collectAll; }
    void collectHeaders(const char *headerKeys[], const size_t headerKeysCount);
    String header(const char *name);
    String header(size_t i);
    String headerName(size_t i);
    int headers();
    bool hasHeader(const char *name);

    int getSize(void) { return size_; }
    const String &getLocation(void) { return location_; }
    NetworkClient &getStream(void);
    NetworkClient *getStreamPtr(void);
    int writeToStream(Stream *stream);
    String getString(void);

    static String errorToString(int error);

  private:
    struct Pair {
        String key;
        String value;
    };

    NetworkClient own_;
    NetworkClient *client_ = nullptr;
    String host_;
    uint16_t port_ = 0;
    String uri_;
    bool begun_ = false;
    bool reuse_ = true;
    bool http10_ = false;
    bool collect_all_ = false;
    bool can_reuse_ = false;
    int32_t connect_timeout_ = HTTPCLIENT_DEFAULT_TCP_TIMEOUT;
    uint16_t timeout_ = HTTPCLIENT_DEFAULT_TCP_TIMEOUT;
    followRedirects_t follow_ = HTTPC_DISABLE_FOLLOW_REDIRECTS;
    uint16_t redirect_limit_ = 10;
    String user_agent_ = "ESP32HTTPClient";
    String authorization_;
    String authorization_type_ = "Basic";
    String headers_;
    std::vector<Pair> wanted_;
    int code_ = 0;
    int size_ = -1;
    transferEncoding_t encoding_ = HTTPC_TE_IDENTITY;
    String location_;

    bool parse(const String &url);
    bool connect();
    bool send_header(const char *type, size_t length);
    int read_header();
    int fail(int error);
    bool line(String &into);
    int body(Stream *to, String *text);
    int piece(Stream *to, String *text, int length);
};

#endif
