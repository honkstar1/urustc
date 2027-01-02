// /Zp and /ZpN limit the alignment of members as `#pragma pack` does.
struct Members {
    char c;
    double d;
};
static_assert(sizeof(Members) == 8 + CASE_PACK, "the packing limit");
#ifdef __OPTIMIZE__
static_assert(CASE_PACK == 8, "-Oz");
#endif
