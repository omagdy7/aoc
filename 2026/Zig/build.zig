const std = @import("std");

const day_count = 12;

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});

    // Shared code available to every day via `@import("aoc")`.
    const aoc = b.addModule("aoc", .{
        .root_source_file = b.path("src/aoc.zig"),
        .target = target,
        .optimize = optimize,
    });

    for (1..day_count + 1) |day| {
        const name = b.fmt("day{d:0>2}", .{day});

        const exe = b.addExecutable(.{
            .name = name,
            .root_module = b.createModule(.{
                .root_source_file = b.path(b.fmt("src/day{d:0>2}.zig", .{day})),
                .target = target,
                .optimize = optimize,
                .imports = &.{
                    .{ .name = "aoc", .module = aoc },
                },
            }),
        });

        b.installArtifact(exe);

        const run_cmd = b.addRunArtifact(exe);
        run_cmd.addPassthruArgs();

        const run_step = b.step(
            b.fmt("run-{s}", .{name}),
            b.fmt("Run day {d:0>2}", .{day}),
        );
        run_step.dependOn(&run_cmd.step);

        // Also accept the unpadded form, e.g. `zig build run-day1`.
        if (day < 10) {
            const alias_step = b.step(
                b.fmt("run-day{d}", .{day}),
                b.fmt("Run day {d:0>2}", .{day}),
            );
            alias_step.dependOn(&run_cmd.step);
        }
    }
}
