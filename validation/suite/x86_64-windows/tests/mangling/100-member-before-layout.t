// The offset of a member is in the name of an instantiation, so it has to be
// known even where nothing else has needed the layout of the class yet.
extern "C" int printf(const char *, ...);

struct Node {
    int *first, *second, *third;
    int plain, last;
};
struct Base {
    int *link;
};
struct Derived : Node, Base {
    int *own;
};
struct Unions {
    int *before;
    union {
        int *left;
        long number;
    };
    union {
        int *right;
        struct {
            int *inner, *last;
        };
    };
};

template <class Owner, class Type, Type *Owner::*Member>
struct Link {
    static Type **next(Owner &owner) { return &(owner.*Member); }
};
template <class Access>
struct Walk {
    static int &count() {
        static int calls;
        return ++calls;
    }
};
template <int Node::*Member>
int which() {
    static int calls;
    return ++calls;
}

int first(), second(), third(), own(), plain(), last(), unions();

#ifdef CALLEE
int first() { return Walk<Link<Node, int, &Node::first>>::count(); }
int second() { return Walk<Link<Node, int, &Node::second>>::count(); }
int third() { return Walk<Link<Node, int, &Node::third>>::count(); }
int own() { return Walk<Link<Derived, int, &Derived::own>>::count(); }
int plain() { return which<&Node::plain>(); }
int last() { return which<&Node::last>(); }
int unions() {
    return Walk<Link<Unions, int, &Unions::before>>::count() * 1000 + Walk<Link<Unions, int, &Unions::left>>::count() * 100 +
           Walk<Link<Unions, int, &Unions::right>>::count() * 10 + Walk<Link<Unions, int, &Unions::last>>::count();
}
#else
// The same instantiations as in the other file, so the counters are shared.
int main() {
    printf("%d %d %d\n", Walk<Link<Node, int, &Node::first>>::count(),
           Walk<Link<Node, int, &Node::second>>::count(), Walk<Link<Node, int, &Node::third>>::count());
    printf("%d %d %d\n", Walk<Link<Derived, int, &Derived::own>>::count(), which<&Node::plain>(),
           which<&Node::last>());
    second();
    third();
    third();
    Walk<Link<Unions, int, &Unions::right>>::count();
    Walk<Link<Unions, int, &Unions::last>>::count();
    Walk<Link<Unions, int, &Unions::last>>::count();
    printf("%d\n", unions());
    last();

    printf("%d %d %d %d %d %d\n", first(), second(), third(), own(), plain(), last());
    Node node;
    printf("%d\n", (int)(Link<Node, int, &Node::third>::next(node) - Link<Node, int, &Node::first>::next(node)));
}
#endif
