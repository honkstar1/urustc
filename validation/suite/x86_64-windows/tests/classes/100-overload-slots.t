// Overloaded virtual functions keep their slots in a unit that defines some of them outside the class.
extern "C" int printf(const char*, ...);
extern "C" int puts(const char*);
struct File
{
	virtual ~File();
	virtual int Open(const char* Name, int Flags);
	virtual int Open(const char* Name, bool Write) = 0;
	virtual int Close(int Code);
	virtual int Close(bool Now);
	virtual int Close();
	int Copy(const char* Name);
};
struct Disk : File
{
	int Open(const char* Name, bool Write) override;
	int Close(bool Now) override;
};
File* Make();
#ifdef CALLEE
int Disk::Open(const char* Name, bool Write) { return Name[0] + Write; }
int Disk::Close(bool Now) { return 20 + Now; }
File* Make() { return new Disk; }
#else
int File::Close() { return 30; }
int File::Open(const char* Name, int Flags) { return 1000 + Name[0] + Flags; }
int File::Close(int Code) { return 40 + Code; }
File::~File() { puts("~File"); }
int File::Close(bool Now) { return 50 + Now; }
int File::Copy(const char* Name) { return Open(Name, true) * 10000 + Open(Name, 7); }
struct Plain : File
{
	int Open(const char*, bool) override { return 5; }
};
int main()
{
	File* F = Make();
	printf("%d %d %d %d %d\n", F->Copy("a"), F->Open("b", false), F->Close(3), F->Close(true), F->Close());
	delete F;
	Plain P;
	File& R = P;
	printf("%d %d %d %d %d\n", R.Copy("a"), R.Open("b", false), R.Close(3), R.Close(true), R.Close());
}
#endif
