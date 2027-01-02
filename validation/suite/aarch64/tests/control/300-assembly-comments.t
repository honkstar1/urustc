// A `#` begins a comment where a statement could begin, up to the end of the line. Anywhere else it
// stands in front of a number.
extern "C" long sum(long left, long right);
extern "C" long difference(long left, long right);

asm("# The module has comments, too; brk #5\n"
    ".pushsection .text\n"
    ".globl difference\n"
    "difference: # behind a label\n"
    "sub x0, x0, x1\n"
    "#\n"
    "\t#add x0, x0, #100\n"
    "ret; # the end\n"
    ".popsection\n");

__attribute__((noinline)) long inlined(const long* value)
{
    long result;
    asm("# %1\n"
        "ldr %0, [%1, #8] // #16\n"
        "1: # %0\n"
        "add %0, %0, # 1;#%0" : "=&r"(result) : "r"(value) : "memory");
    return result;
}

int main()
{
    const long values[] = {1, 30};
    // Only a comment: it keeps its operand alive.
    asm volatile("# %0" : : "r"(values) : "memory");
    if (sum(1, 2) != 28 || difference(9, 4) != 5)
        return 1;
    return inlined(values) == 31 ? 42 : 2;
}
