// std::type_info as the Microsoft C++ runtime (vcruntime) lays it out, so the
// RTTI tests need no system headers.
typedef unsigned long long type_info_size;
struct __type_info_node;
extern __type_info_node __type_info_root_node;
extern "C" {
struct __std_type_info_data { const char *_UndecoratedName; const char _DecoratedName[1]; };
int __std_type_info_compare(const __std_type_info_data *, const __std_type_info_data *);
type_info_size __std_type_info_hash(const __std_type_info_data *);
const char *__std_type_info_name(__std_type_info_data *, __type_info_node *);
}
namespace std {
class type_info {
public:
  type_info(const type_info &) = delete;
  type_info &operator=(const type_info &) = delete;
  virtual ~type_info();
  bool operator==(const type_info &other) const { return __std_type_info_compare(&_Data, &other._Data) == 0; }
  bool before(const type_info &other) const { return __std_type_info_compare(&_Data, &other._Data) < 0; }
  type_info_size hash_code() const { return __std_type_info_hash(&_Data); }
  const char *name() const { return __std_type_info_name(&_Data, &__type_info_root_node); }
  const char *raw_name() const { return _Data._DecoratedName; }

private:
  mutable __std_type_info_data _Data;
};
}
