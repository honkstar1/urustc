// A table whose deleting destructor is the last thing a unit needs still gets that function.
extern "C" int printf(const char*, ...);
struct Base
{
	virtual ~Base();
	virtual int Get(const char* Name, bool Write) = 0;
};
Base* Make();
#ifdef CALLEE
struct Leaf : Base
{
	int Get(const char* Name, bool Write) override;
};
int Leaf::Get(const char* Name, bool Write) { return Name[0] + Write; }
Base* Make() { return new Leaf; }
#else
Base::~Base() { printf("~Base\n"); }
int main()
{
	Base* B = Make();
	printf("%d\n", B->Get("a", true));
	delete B;
}
#endif
