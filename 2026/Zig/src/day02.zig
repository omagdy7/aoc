const std = @import("std");
const aoc = @import("aoc");

const compass = struct {
    from: u8,
    to: u8,
};

fn build_distance_matrix(waypoint: []const u8, allocator: std.mem.Allocator) !std.AutoHashMap(compass, usize) {
    var waypoints: std.ArrayList(u8) = .empty;
    defer waypoints.deinit(allocator);
    for (waypoint) |point| {
        try waypoints.append(allocator, point);
    }
    const len = waypoints.items.len;
    var distance_matrix: std.AutoHashMap(compass, usize) = std.AutoHashMap(compass, usize).init(allocator);
    for (0..len) |i| {
        for (0..len) |j| {
            if (i == j) {
                try distance_matrix.put(compass{ .from = waypoints.items[i], .to = waypoints.items[j] }, len);
            } else if (j > i) {
                try distance_matrix.put(compass{ .from = waypoints.items[i], .to = waypoints.items[j] }, j - i);
            } else {
                try distance_matrix.put(compass{ .from = waypoints.items[i], .to = waypoints.items[j] }, len - @abs(i - j));
            }
        }
    }
    return distance_matrix;
}

fn solve_part_one(data: []const u8, allocator: std.mem.Allocator) !usize {
    var distance_matrix = try build_distance_matrix("roygbv", allocator);
    errdefer distance_matrix.deinit();
    var ans: usize = 0;
    var cur_char: u8 = 'r';
    const trimmed = std.mem.trim(u8, data, " \t\n\r");
    for (trimmed) |char| {
        const distance = distance_matrix.get(compass{ .from = cur_char, .to = char });
        ans += distance.?;
        cur_char = char;
    }
    return ans;
}

const ORDER: []const u8 = "rvbgyo";

fn rank(c: u8) usize {
    return std.mem.indexOfScalar(u8, ORDER, c).?;
}

fn solve_part_two(data: []const u8, allocator: std.mem.Allocator) !usize {
    var distance_matrix = try build_distance_matrix("roygbv", allocator);
    errdefer distance_matrix.deinit();
    var ans: usize = 0;
    var cur_char: u8 = 'r';
    const trimmed = std.mem.trim(u8, data, " \t\n\r");
    const sorted = try allocator.dupe(u8, trimmed);
    defer allocator.free(sorted);
    std.mem.sort(u8, sorted, {}, struct {
        fn lessThan(_: void, a: u8, b: u8) bool {
            return rank(a) < rank(b);
        }
    }.lessThan);
    for (sorted) |char| {
        const distance = distance_matrix.get(compass{ .from = cur_char, .to = char });
        ans += distance.?;
        cur_char = char;
    }
    return ans;
}

pub fn main() !void {
    const allocator = std.heap.page_allocator;

    const test_file = @embedFile("./input/day_2.test");
    const prod_file = @embedFile("./input/day_2.prod");

    std.debug.print("part_1 test: {}\n", .{try solve_part_one(test_file, allocator)});
    std.debug.print("part_1 prod: {}\n", .{try solve_part_one(prod_file, allocator)});
    std.debug.print("part_2 test {}\n", .{try solve_part_two(test_file, allocator)});
    std.debug.print("part_2 prod {}\n", .{try solve_part_two(prod_file, allocator)});
}
