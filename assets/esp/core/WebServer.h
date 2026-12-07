// `WebServer`: the board answers a browser. A sketch says which routine answers which
// address, and calls handleClient() in its loop.
//
// Written for Kislap after the class of the same name in the Arduino core of Espressif: what
// sketches use of it is here, by the same names. What is not: files sent to the board in
// pieces (uploads), pages read from a file system, and logging in with a digest.
#ifndef KISLAP_WEBSERVER_H
#define KISLAP_WEBSERVER_H

#include <functional>

#include "Arduino.h"
#include "HTTP_Method.h"
#include "NetworkClient.h"
#include "NetworkServer.h"

enum HTTPUploadStatus { UPLOAD_FILE_START, UPLOAD_FILE_WRITE, UPLOAD_FILE_END, UPLOAD_FILE_ABORTED };
enum HTTPClientStatus { HC_NONE, HC_WAIT_READ, HC_WAIT_CLOSE };
enum HTTPAuthMethod { BASIC_AUTH, DIGEST_AUTH, OTHER_AUTH };

#define HTTP_MAX_DATA_WAIT 5000
#define HTTP_MAX_POST_WAIT 5000
#define HTTP_MAX_SEND_WAIT 5000
#define HTTP_MAX_CLOSE_WAIT 5000
#define CONTENT_LENGTH_UNKNOWN ((size_t)-1)
#define CONTENT_LENGTH_NOT_SET ((size_t)-2)

class WebServer {
  public:
    typedef std::function<void(void)> THandlerFunction;

    WebServer(IPAddress addr, int port = 80);
    WebServer(int port = 80);
    virtual ~WebServer();

    virtual void begin();
    virtual void begin(uint16_t port);
    virtual void handleClient();
    virtual void close();
    void stop() { close(); }

    bool authenticate(const char *username, const char *password);
    void requestAuthentication(HTTPAuthMethod mode = BASIC_AUTH, const char *realm = nullptr, const String &authFailMsg = String(""));

    void on(const String &uri, THandlerFunction fn);
    void on(const String &uri, HTTPMethod method, THandlerFunction fn);
    void on(const String &uri, HTTPMethod method, THandlerFunction fn, THandlerFunction ufn);
    bool removeRoute(const String &uri);
    bool removeRoute(const String &uri, HTTPMethod method);
    void onNotFound(THandlerFunction fn) { not_found_ = fn; }
    void onFileUpload(THandlerFunction fn) { (void)fn; }

    String uri() const { return uri_; }
    HTTPMethod method() const { return method_; }
    virtual NetworkClient &client() { return client_; }

    String pathArg(unsigned int i) const;
    String arg(const String &name) const;
    String arg(int i) const;
    String argName(int i) const;
    int args() const { return arg_count_; }
    bool hasArg(const String &name) const;
    void collectHeaders(const char *headerKeys[], const size_t headerKeysCount);
    void collectAllHeaders() { collect_all_ = true; }
    String header(const String &name) const;
    String header(int i) const;
    String headerName(int i) const;
    int headers() const { return header_count_; }
    bool hasHeader(const String &name) const;
    int clientContentLength() const { return content_length_; }
    const String version() const { return String(http10_ ? "1.0" : "1.1"); }
    String hostHeader() const { return host_; }

    void send(int code, const char *content_type = nullptr, const String &content = String(""));
    void send(int code, char *content_type, const String &content);
    void send(int code, const String &content_type, const String &content);
    void send(int code, const char *content_type, const char *content);
    void send_P(int code, PGM_P content_type, PGM_P content);
    void send_P(int code, PGM_P content_type, PGM_P content, size_t contentLength);

    void enableDelay(boolean) {}
    void enableCORS(boolean value = true) { cors_ = value; }
    void enableCrossOrigin(boolean value = true) { cors_ = value; }
    void setContentLength(const size_t contentLength) { send_length_ = contentLength; }
    void sendHeader(const String &name, const String &value, bool first = false);
    void sendContent(const String &content);
    void sendContent(const char *content, size_t contentLength);
    void sendContent_P(PGM_P content) { sendContent(content, strlen(content)); }
    void sendContent_P(PGM_P content, size_t size) { sendContent(content, size); }

    static String urlDecode(const String &text);
    static String responseCodeToString(int code);

  protected:
    struct Pair {
        String key;
        String value;
    };
    struct Route {
        String uri;
        HTTPMethod method;
        THandlerFunction fn;
        Route *next;
    };

    NetworkServer server_;
    NetworkClient client_;
    HTTPClientStatus status_ = HC_NONE;
    unsigned long status_change_ = 0;
    Route *routes_ = nullptr;
    Route *last_route_ = nullptr;
    THandlerFunction not_found_ = nullptr;

    HTTPMethod method_ = HTTP_ANY;
    String uri_;
    String host_;
    bool http10_ = false;
    bool cors_ = false;
    bool collect_all_ = false;
    bool chunked_ = false;
    bool head_sent_ = false;
    int content_length_ = 0;
    size_t send_length_ = CONTENT_LENGTH_NOT_SET;
    String response_headers_;

    Pair *args_ = nullptr;
    int arg_count_ = 0;
    Pair *headers_ = nullptr;
    int header_count_ = 0;
    int header_room_ = 0;
    // The parts of the address that a route left open: /led/{} gives one.
    String path_args_[4];
    int path_arg_count_ = 0;

    bool parse_request();
    void parse_arguments(const String &data, bool more);
    void add_argument(const String &key, const String &value);
    void keep_header(const String &name, const String &value);
    bool read_line(String &into);
    void handle_request();
    bool matches(const Route &route);
    void prepare_header(String &response, int code, const char *content_type, size_t contentLength);
    void forget_request();
};

#endif
