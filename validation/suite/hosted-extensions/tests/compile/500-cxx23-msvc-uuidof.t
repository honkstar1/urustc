// __uuidof and _uuidof of a type, an expression and a dependent type or value are const _GUID lvalues.
typedef struct _GUID { unsigned long Data1; unsigned short Data2, Data3; unsigned char Data4[8]; } GUID;
struct __declspec(uuid("00000000-0000-0000-C000-000000000046")) IUnknown { virtual long f(); };
struct __declspec(uuid("{0000010c-0000-0000-C000-000000000046}")) __declspec(novtable) IPersist : IUnknown {};
template <class Q> const GUID& idOf(Q**) { return __uuidof(Q); }
template <class Q> long query(IUnknown*, Q** q) { const _GUID& r = __uuidof(**q); return r.Data1; }
template <class T, const GUID* I = &__uuidof(T)> struct Ptr { static const GUID& id() { return *I; } };
const GUID& a = __uuidof(IUnknown);
const GUID& b = _uuidof(IUnknown);
Ptr<IPersist> p;
static_assert(__is_same(decltype((__uuidof(IUnknown))), const _GUID&));
long g(IUnknown* u, IPersist* q) { idOf(&q); query(u, &q); return __uuidof(q).Data1 + p.id().Data1 + __uuidof(*u).Data2; }
