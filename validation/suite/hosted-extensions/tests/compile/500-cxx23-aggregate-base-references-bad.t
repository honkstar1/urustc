// A temporary bound to the reference member that follows an aggregate's base is still ill-formed: expects "(CWG1696)".
struct Base { int b; };
struct Save : Base { const int& r; };
struct Saver {
    Save ctx;
    Saver() : ctx{Base{1}, 2} {}
};
int main() { return 0; }
