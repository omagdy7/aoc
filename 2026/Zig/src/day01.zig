const std = @import("std");
const aoc = @import("aoc");

const Item = struct {
    val: usize = 0,
    freq: usize = 0,
};

fn byFreqDesc(_: void, a: Item, b: Item) bool {
    return a.freq > b.freq;
}

fn byFreqAsc(_: void, a: Item, b: Item) bool {
    return b.freq > a.freq;
}

fn solve_part_one(data: []const u8, allocator: std.mem.Allocator) !usize {
    var lines = std.mem.splitScalar(u8, data, '\n');

    var freq_list: std.ArrayList(Item) = .empty;
    defer freq_list.deinit(allocator);

    try freq_list.appendNTimes(allocator, .{}, 1000); // 1000 default Items

    while (lines.next()) |line| {
        const trimmed = std.mem.trim(u8, line, " \r\t");
        if (trimmed.len == 0) continue;
        const value = try std.fmt.parseInt(usize, trimmed, 10);
        freq_list.items[value] = .{ .val = value, .freq = freq_list.items[value].freq + 1 };
    }

    std.mem.sort(Item, freq_list.items, {}, byFreqDesc);

    var product: usize = 1;

    for (freq_list.items[0..3]) |item| {
        product *= item.val;
    }

    return product;
}

fn solve_part_two(data: []const u8, allocator: std.mem.Allocator) !usize {
    var lines = std.mem.splitScalar(u8, data, '\n');

    var freq_list: std.ArrayList(Item) = .empty;
    defer freq_list.deinit(allocator);

    try freq_list.appendNTimes(allocator, .{}, 1000); // 1000 default Items

    while (lines.next()) |line| {
        const trimmed = std.mem.trim(u8, line, " \r\t");
        if (trimmed.len == 0) continue;
        const value = try std.fmt.parseInt(usize, trimmed, 10);
        freq_list.items[value] = .{ .val = value, .freq = freq_list.items[value].freq + 1 };
    }

    var new_freq_list: std.ArrayList(Item) = .empty;

    for (freq_list.items) |item| {
        if (item.freq > 0) {
            try new_freq_list.append(allocator, .{ .val = item.val, .freq = item.freq });
        }
    }

    std.mem.sort(Item, new_freq_list.items, {}, byFreqAsc);

    var product: usize = 1;

    for (new_freq_list.items[0..3]) |item| {
        product *= item.val;
    }

    return product;
}

pub fn main(init: std.process.Init) !void {
    const allocator = std.heap.page_allocator;

    const test_file = try std.Io.Dir.cwd().openFile(init.io, "./input/day_1.test", .{});
    defer test_file.close(init.io);

    const prod_file = try std.Io.Dir.cwd().openFile(init.io, "./input/day_1.prod", .{});
    defer prod_file.close(init.io);

    var test_buffer: [4096]u8 = undefined;
    var test_reader = test_file.reader(init.io, &test_buffer);
    const test_data = try test_reader.interface.allocRemaining(
        allocator,
        .limited(1024 * 1024),
    );
    defer allocator.free(test_data);

    var prod_buffer: [4096]u8 = undefined;
    var prod_reader = prod_file.reader(init.io, &prod_buffer);
    const prod_data = try prod_reader.interface.allocRemaining(
        allocator,
        .limited(1024 * 1024),
    );
    defer allocator.free(prod_data);

    std.debug.print("part_1 test: {}\n", .{try solve_part_one(test_data, allocator)});
    std.debug.print("part_1 prod: {}\n", .{try solve_part_one(prod_data, allocator)});
    std.debug.print("part_2 test {}\n", .{try solve_part_two(test_data, allocator)});
    std.debug.print("part_2 prod {}\n", .{try solve_part_two(prod_data, allocator)});
}
