// An explicit instantiation of a class defines every member, including the
// ones its own object never uses; the other object only declares them.
extern "C" int printf(const char*, ...);
template <class T> struct Stack {
  T items[4]; int used = 0;
  static int made;
  Stack() { ++made; }
  void push(T v);
  T pop();
  virtual int size() const;
  struct Mark { int at; int depth() const; };
  Mark mark() const { return {used}; }
};
#ifdef CALLEE
template <class T> int Stack<T>::made = 0;
template <class T> void Stack<T>::push(T v) { items[used++] = v; }
template <class T> T Stack<T>::pop() { return items[--used]; }
template <class T> int Stack<T>::size() const { return used; }
template <class T> int Stack<T>::Mark::depth() const { return at * 10; }
template struct Stack<int>;
template struct Stack<const char*>;
#else
extern template struct Stack<int>;
extern template struct Stack<const char*>;
int main() {
  Stack<int> a; a.push(3); a.push(4);
  Stack<const char*> b; b.push("text");
  printf("size %d mark %d\n", a.size(), a.mark().depth());
  printf("pop %d\n", a.pop());
  printf("pop %s\n", b.pop());
  printf("left %d %d\n", a.size(), b.size());
  printf("made %d %d\n", Stack<int>::made, Stack<const char*>::made);
  return 0;
}
#endif
