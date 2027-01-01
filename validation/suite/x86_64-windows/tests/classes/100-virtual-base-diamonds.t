// Virtual bases in Microsoft's ABI: several vbptrs of one name, nested virtual bases and overriders from deep classes.
extern "C" int printf(const char*, ...);

struct Ios { long long state; void* buf; Ios() : state(0), buf(0) {} virtual ~Ios() { printf("~Ios "); } virtual int kind() { return 1; } };
struct In : virtual Ios { long long count; In(void* b) : count(1) { buf = b; } ~In() override { printf("~In "); } virtual int in() { return 2; } };
struct Out : virtual Ios { long long wide; Out() : wide(3) {} ~Out() override { printf("~Out "); } virtual int out() { return (int)wide; } };
struct Both : In, Out { Both(void* b) : In(b) {} ~Both() override { printf("~Both "); } };
struct Stream : Both { int own[4]; Stream() : Both(own) {} int kind() override { return 40 + own[0]; } };

struct Top { int t = 11; virtual int top() { return t; } };
struct Mid : virtual Top { int m = 12; virtual int mid() { return m + t; } };
struct Second { int s = 13; virtual int second() { return s; } };
struct Deep : virtual Mid, Second {
    int d = 14;
    Deep() {}
    int top() override { return d + t; }
    int mid() override { return d + m; }
};
struct Leaf : Deep {
    int leaf = 15;
    Leaf() {}
    int second() override { return leaf + s + t + m; }
};

static void show(Ios& i) { printf("kind=%d ", i.kind()); }
static void tree(Leaf& j) {
    Top* top = &j;
    Mid* mid = &j;
    Second* second = &j;
    printf("%d %d %d ", top->top(), mid->mid(), second->second());
    printf("%d %d %d %d\n", (int)((char*)top - (char*)&j), (int)((char*)mid - (char*)&j), (int)((char*)second - (char*)&j), j.leaf);
}

#ifdef CALLEE
extern "C" Stream* make_stream() { return new Stream; }
extern "C" Leaf* make_leaf() { return new Leaf; }
extern "C" void check(Stream* s, Leaf* j) {
    In* in = s;
    Out* out = s;
    printf("%d %d %d %d ", in->in(), out->out(), (int)in->count, out->buf == s->own);
    show(*in);
    show(*out);
    printf("\n");
    tree(*j);
}
#else
extern "C" Stream* make_stream();
extern "C" Leaf* make_leaf();
extern "C" void check(Stream*, Leaf*);

int main() {
    printf("%d %d %d %d\n", (int)sizeof(In), (int)sizeof(Out), (int)sizeof(Both), (int)sizeof(Stream));
    printf("%d %d %d\n", (int)sizeof(Mid), (int)sizeof(Deep), (int)sizeof(Leaf));
    Stream* s = make_stream();
    s->own[0] = 2;
    Leaf* j = make_leaf();
    check(s, j);
    Ios* i = s;
    printf("%d %d\n", i->kind(), (int)((char*)i - (char*)s));
    tree(*j);
    Out* o = s;
    delete o;
    printf("\n");
    {
        Stream local;
        local.own[0] = 0;
        show(static_cast<Out&>(local));
        Leaf leaf;
        tree(leaf);
        Deep& deep = leaf;
        printf("%d %d\n", deep.mid(), deep.top());
    }
    printf("\n");
    return 0;
}
#endif
