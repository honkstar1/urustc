// A pointer to a noexcept function takes no function that may throw: "no overloaded function matches the target type".
double twice(double x);
float twice(float x);
float (*f)(float) noexcept = twice;
