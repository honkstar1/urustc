// A struct's flexible array must still be last, also in Microsoft C: expected "a flexible array must be the last member".
struct s { int values[]; int count; };
