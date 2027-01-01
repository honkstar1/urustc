// __uuidof of a type without a uuid is an error.
struct _GUID { unsigned long Data1; };
struct Plain {};
const _GUID *plain() { return &__uuidof(Plain); }
