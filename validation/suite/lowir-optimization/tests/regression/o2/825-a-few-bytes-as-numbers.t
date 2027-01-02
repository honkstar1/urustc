# Whether a few bytes are the same shows in a word or two of them. The second
# piece ends where the bytes end: one byte for nine, and four that overlap the
# word for eleven. Up to 32 bytes take less than a call: the 21 bytes of a name
# are two words and a third one that ends with the name.
declare function @memcmp(%a : ptr, %b : ptr, %n : i64) -> i32 [linkage=c]
global @text : obj<16x1> = {
  i64 7306080436612131181
  i64 8387227943140615968
}
global @other : obj<16x1> = {
  i64 7306080436612131181
  i64 8387227943140616224
}
function @nine(%a : ptr, %b : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 9)
    %same = cmp eq i32 %order, 0
    return i1 %same
}
function @eleven(%a : ptr, %b : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 11)
    %same = cmp eq i32 %order, 0
    return i1 %same
}
function @five(%a : ptr, %b : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 5)
    %differ = cmp ne i32 %order, 0
    return i1 %differ
}
global @long : obj<24x1> = {
  i64 7306080436612131181
  i64 8387227943140615968
  i64 7306080436612131181
}
global @longer : obj<24x1> = {
  i64 7306080436612131181
  i64 8387227943140615968
  i64 7378697629483820646
}
function @twenty_one(%a : ptr, %b : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %order = call i32 @memcmp(%a, %b, 21)
    %same = cmp eq i32 %order, 0
    return i1 %same
}

# A pair of an address and a length often moves as two numbers. The address in
# the table is known, and so are the bytes there: the text is compared with
# numbers that are part of the code.
global @text_of_nine : obj<16x1> [storage=readonly] = {
  i64 7306080436612131181
  i64 8387227943140615968
}
global @table : obj<16x8> [storage=readonly] = {
  ptr addr @text_of_nine
  i64 9
}
function @is_the_name(%a : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %word = load i64 @table
    %name = copy ptr %word
    %order = call i32 @memcmp(%a, %name, 9)
    %same = cmp eq i32 %order, 0
    return i1 %same
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = addr @text
    %b = addr @other
    %nine = call i1 @nine(%a, %b)
    %eleven = call i1 @eleven(%a, %b)
    %five = call i1 @five(%a, %b)
    %name = call i1 @is_the_name(%a)
    %next = index i8 %a, 1
    %no_name = call i1 @is_the_name(%next)
    %one = select i32 %nine, 0, 1
    %two = select i32 %eleven, 2, %one
    %three = select i32 %five, 3, %two
    %four = select i32 %name, %three, 4
    %five_ = select i32 %no_name, 5, %four
    %c = addr @long
    %d = addr @longer
    %not = call i1 @twenty_one(%c, %d)
    %also = call i1 @twenty_one(%c, %c)
    %six = select i32 %not, 6, %five_
    %seven = select i32 %also, %six, 7
    return i32 %seven
}
