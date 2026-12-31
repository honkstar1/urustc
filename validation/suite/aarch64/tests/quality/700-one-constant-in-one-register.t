// A constant that several operations use has to reach a vector register once.
extern "C" {
float scaled(float a, float b, float c) {
    return a * 0.57735f + b * 0.57735f + c * 0.57735f;
}
double chosen(double a, double b) {
    if (a >= 0.1) return b / 0.1;
    return b * 0.1;
}
float ones(float a, float b) {
    return (a + 1.0f) * (b + 1.0f);
}
// Another number needs the register in between.
float mixed(float a, float b) {
    return (a + 1.0f) * (b + 3.0f) * (a - b + 1.0f);
}
}
