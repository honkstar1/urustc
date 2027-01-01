// -fno-rtti-data (/GR-) keeps type data out of vftables: casts and typeid
// still compile, and those that need no object at run time work.
#include "type_info.h"
extern "C" int printf(const char*, ...);
struct Animal { virtual int legs() { return 0; } int id = 1; };
struct Dog : Animal { int legs() override; int age = 7; };
int reached(Animal* a, bool look);
const std::type_info& dog_type();
Animal* make_dog();
#ifdef CALLEE
int Dog::legs() { return 4; }
// Only a caller that passes `look` would ask the runtime.
int reached(Animal* a, bool look) {
  if (look) { if (Dog* d = dynamic_cast<Dog*>(a)) return d->age; return typeid(*a) == typeid(Dog); }
  return a->legs();
}
const std::type_info& dog_type() { return typeid(Dog); }
Animal* make_dog() { static Dog dog; return &dog; }
#else
int main() {
  Animal* a = make_dog();
  printf("legs %d\n", reached(a, false));
  printf("same type %d, other type %d\n", dog_type() == typeid(Dog), dog_type() == typeid(Animal));
  Dog d;
  Animal* up = dynamic_cast<Animal*>(&d);
  printf("up %d, id %d, legs %d\n", up == &d, up->id, up->legs());
  return 0;
}
#endif
