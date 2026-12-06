const std = @import("std");
const aoc = @import("aoc");

pub fn main(init: std.process.Init) !void {
    _ = init;
    try aoc.run(11);
}
