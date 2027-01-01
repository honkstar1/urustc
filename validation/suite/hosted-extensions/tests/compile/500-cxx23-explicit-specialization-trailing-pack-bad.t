// Neither template is more specialized: "a declaration matches several function templates".
template <class T> void h(T, int*);
template <class T> void h(int*, T);
template <> void h(int*, int*);
int main() { return 0; }
