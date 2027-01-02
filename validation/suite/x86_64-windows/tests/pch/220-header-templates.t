// clang-cl instantiates the templates that a header uses when it saves the
// header. A template that only the unit defines waits for it, and the object is
// the same as with the header read as text. A name that only the unit declares
// comes too late, as it does in clang-cl, unless the option is off.
