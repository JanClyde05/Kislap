#ifndef Printable_h
#define Printable_h

#include <stdlib.h>

class Print;

// Something that knows how to print itself.
class Printable {
  public:
    virtual ~Printable() {}
    virtual size_t printTo(Print &to) const = 0;
};

#endif
