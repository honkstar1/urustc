// A copy of 24 bytes takes a vector and a word. Two vectors would do as well,
// but both write the bytes from 8 to 16: whoever then reads a field that lies
// partly in the first store and partly in the second waits for both.
extern "C" {
struct Ray {
    float ox, oy, oz, dx, dy, dz;
};
struct Mark {
    unsigned char at[20];
};

void copied(Ray* to, const Ray* from) {
    *to = *from;
}
void marked(Mark* to, const Mark* from) {
    *to = *from;
}
void cleared(Ray* to) {
    *to = Ray();
}
}
