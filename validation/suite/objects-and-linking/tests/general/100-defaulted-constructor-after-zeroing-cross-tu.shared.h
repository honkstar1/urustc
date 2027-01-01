#pragma once

template<class T> struct Head {
  T value;
  constexpr Head() : value() {}
};
template<class T> struct Pair : Head<T*> {
  constexpr Pair() noexcept : Head<T*>() {}
};
template<class T> struct Storage {
  Pair<T> pair;
  Storage() = default;
  Storage(T*) : pair() {}
};
template<class T> struct Data : Storage<T> {
  using Storage<T>::Storage;
  Data(Data&&) = default;
};
template<class T> struct Owner {
  Data<T> data;
  constexpr Owner() noexcept : data() {}
};

void use(void*);
void own();
