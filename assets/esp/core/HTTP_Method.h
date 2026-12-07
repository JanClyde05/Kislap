// The ways a page can be asked for, with the numbers the Arduino core of Espressif has.
#ifndef _HTTP_Method_H_
#define _HTTP_Method_H_

typedef enum http_method {
    HTTP_DELETE = 0,
    HTTP_GET = 1,
    HTTP_HEAD = 2,
    HTTP_POST = 3,
    HTTP_PUT = 4,
    HTTP_CONNECT = 5,
    HTTP_OPTIONS = 6,
    HTTP_TRACE = 7,
    HTTP_PATCH = 28
} HTTPMethod;

#define HTTP_ANY (HTTPMethod)(255)

#endif
