// -fno-rtti-data leaves out the type descriptors, also with -frtti.
extern "C" int printf(const char *, ...);
struct Shape
{
	virtual ~Shape();
	virtual int sides() const;
};
struct Square : Shape
{
	int sides() const override;
};
Shape *make(int);
#ifdef CALLEE
Shape::~Shape() { }
int Shape::sides() const { return 0; }
int Square::sides() const { return 4; }
Shape *make(int square) { return square ? new Square : new Shape; }
#else
int main()
{
	for (int i = 0; i < 2; i++)
	{
		Shape *shape = make(i);
		printf("%d\n", shape->sides());
		delete shape;
	}
}
#endif
