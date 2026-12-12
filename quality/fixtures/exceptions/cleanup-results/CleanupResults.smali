.class public final LCleanupResults;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static afterLoop(II)I
    .locals 3
    const/4 p1, 0x0
    :goto_0
    const/4 v0, 0x3
    const/16 v1, 0xb
    const/4 v2, 0x6
    if-ge p1, v0, :cond_1
    if-nez p0, :cond_0
    goto :goto_1
    :cond_0
    const/4 v0, 0x5
    :try_start_0
    invoke-static {v0, p0}, LCleanupResults;->mark(II)I
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/lit8 p1, p1, 0x1
    goto :goto_0
    :catchall_0
    move-exception p1
    invoke-static {v2, p0}, LCleanupResults;->mark(II)I
    move-result v0
    sub-int/2addr p0, v0
    invoke-static {v1, p0}, LCleanupResults;->mark(II)I
    throw p1
    :cond_1
    :goto_1
    invoke-static {v2, p0}, LCleanupResults;->mark(II)I
    move-result p1
    sub-int/2addr p0, p1
    invoke-static {v1, p0}, LCleanupResults;->mark(II)I
    return p0
.end method

.method public static escapingWrite(II)I
    .locals 3
    const/16 v0, 0x9
    const/16 v1, 0xa
    const/4 v2, 0x3
    :try_start_0
    invoke-static {v0, v2}, LCleanupResults;->mark(II)I
    move-result v0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/2addr p1, v0
    add-int/lit8 p1, p1, 0x0
    :try_start_1
    invoke-static {v1, p0}, LCleanupResults;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception v0
    add-int/lit8 p1, p1, 0x0
    invoke-static {v1, p0}, LCleanupResults;->mark(II)I
    throw v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :catch_0
    move-exception p0
    :goto_0
    invoke-static {v2, p1}, LCleanupResults;->mark(II)I
    move-result p0
    return p0
.end method

.method public static rethrow(II)I
    .locals 2
    const/4 v0, 0x7
    const/16 v1, 0xe
    :try_start_0
    invoke-static {v0, p1}, LCleanupResults;->mark(II)I
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    xor-int/lit8 p1, p1, 0x3
    :try_start_1
    invoke-static {v1, p1}, LCleanupResults;->mark(II)I
    goto :goto_1
    :catchall_0
    move-exception v0
    xor-int/lit8 p1, p1, 0x3
    invoke-static {v1, p1}, LCleanupResults;->mark(II)I
    throw v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :catch_0
    move-exception v0
    if-le p0, p1, :cond_0
    const/16 p0, 0x10
    goto :goto_0
    :cond_0
    const/16 p0, 0x11
    :goto_0
    invoke-static {p0, p1}, LCleanupResults;->mark(II)I
    :goto_1
    const/4 p0, 0x0
    return p0
.end method

.method public static reset(II)I
    .locals 2
    add-int/lit8 p1, p0, 0x2
    const/4 v0, 0x3
    :try_start_0
    invoke-static {v0, p1}, LCleanupResults;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    xor-int/2addr p1, v0
    const/16 v0, 0x8
    const/16 v1, 0xc
    :try_start_1
    invoke-static {v0, p0}, LCleanupResults;->mark(II)I
    move-result v0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    xor-int/2addr p0, v0
    :try_start_2
    invoke-static {v1, p1}, LCleanupResults;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception p0
    invoke-static {v1, p1}, LCleanupResults;->mark(II)I
    throw p0
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception p0
    const/4 p0, 0x0
    :goto_0
    return p0
.end method
