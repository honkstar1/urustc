// Without Microsoft mode a flexible array in a union stays rejected: expected "a flexible array must be the last member".
union u { int values[]; char c; };
