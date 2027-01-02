struct Base {
    int x;
};
struct Local {
    ~Local();
    int x;
};

void private_helper();

struct __declspec(dllimport) Registry {
    static Registry &out();
    Base &taken_reference() { return event; }
    bool taken_test() const { return stage == limit && taken_inner(); }
    const char *taken_name(int which) const {
        if (which == 0)
            return "none";
        return which > stage ? "late" : out().names[which];
    }
    void taken_store(int value) {
        stage = value;
        ++event.x;
    }
    __forceinline int taken_forced() const { return event.x - 1; }

    // These name something that the unit cannot, or are never inlined.
    void kept_private() { private_helper(); }
    int kept_class() {
        Local local{stage};
        return local.x;
    }
    __declspec(noinline) int kept_noinline() { return stage; }
    int kept_address() { return stage; }

  private:
    bool taken_inner() const { return event.x > 4; }
    static const int limit = 3;
    Base event;
    int stage;
    const char *names[4];
};

// Recursion leaves a call, which is the other image's.
__declspec(dllimport) __forceinline int kept_forced(int n) {
    return n < 2 ? n : kept_forced(n - 1) + kept_forced(n - 2);
}

struct __declspec(dllimport) Interface {
    virtual void kept_virtual();

  protected:
    virtual ~Interface() {}
};
struct Use : Interface {
    ~Use() override {}
};

enum class Kind : unsigned char { A, B, C };
__declspec(dllimport) inline bool taken_kind(Kind kind) {
    return kind == Kind::A || kind == Kind::B;
}
template <int N>
__declspec(dllimport) void taken_blend(const Base &, Base &);
template <>
__declspec(dllimport) inline void taken_blend<0>(const Base &a, Base &b) {
    b.x += a.x;
}

// Only a line after the use imports what this calls.
template <class T> struct Late {
    static int late_value() { return sizeof(T); }
};
struct __declspec(dllimport) LateUser {
    static int kept_late() { return Late<int>::late_value(); }
};
extern template struct __declspec(dllimport) Late<int>;
int late() { return LateUser::kept_late(); }

int user(Kind kind, int which) {
    Registry &r = Registry::out();
    taken_blend<0>(Base{1}, r.taken_reference());
    r.taken_store(which);
    return r.taken_reference().x + r.taken_test() + taken_kind(kind) + r.taken_name(which)[0];
}
int forced(Registry &r, int n) { return r.taken_forced() + kept_forced(n); }
int kept(Registry &r) {
    r.kept_private();
    return r.kept_class() + r.kept_noinline();
}
auto address() { return &Registry::kept_address; }
void drop(Use *use) { delete use; }
Use *make() { return new Use; }
