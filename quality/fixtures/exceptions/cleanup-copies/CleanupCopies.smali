.class public final LCleanupCopies;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static compare(II)I
    .locals 2
    const/4 v0, 0x4
    const/16 v1, 0x9
    :try_start_0
    invoke-static {v0, p0}, LCleanupCopies;->mark(II)I
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    :try_start_1
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception p1
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    throw p1
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :catch_0
    move-exception p1
    move p1, p0
    :goto_0
    if-lt p1, p0, :cond_0
    const/4 p0, 0x0
    goto :goto_1
    :cond_0
    const/4 p0, 0x1
    :goto_1
    return p0
.end method

.method public static reset(II)I
    .locals 2
    const/4 p1, 0x3
    :try_start_0
    invoke-static {p1, p0}, LCleanupCopies;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    const/4 v0, 0x4
    const/16 v1, 0x9
    :try_start_1
    invoke-static {v0, p0}, LCleanupCopies;->mark(II)I
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :try_start_2
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception p1
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    throw p1
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception p1
    const/4 p1, 0x0
    :goto_0
    add-int/2addr p1, p0
    return p1
.end method

.method public static commit(II)I
    .locals 4
    const/4 p1, 0x3
    :try_start_0
    invoke-static {p1, p0}, LCleanupCopies;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    const/4 v0, 0x4
    const/16 v1, 0x9
    const/4 v2, 0x0
    const/4 v3, 0x5
    :try_start_1
    invoke-static {v0, p0}, LCleanupCopies;->mark(II)I
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :try_start_2
    invoke-static {v3, v2}, LCleanupCopies;->mark(II)I
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception p1
    invoke-static {v3, v2}, LCleanupCopies;->mark(II)I
    invoke-static {v1, p0}, LCleanupCopies;->mark(II)I
    throw p1
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception p1
    move p1, p0
    :goto_0
    if-lt p1, p0, :cond_0
    const/4 p1, -0x1
    goto :goto_1
    :cond_0
    const/4 p1, 0x1
    :goto_1
    mul-int/2addr p1, p0
    return p1
.end method

.method public static emptyEntry(II)I
    .locals 5
    xor-int/2addr p0, p1
    const/16 v0, 0xf
    const/4 v1, 0x3
    const/16 v2, 0x8
    const/4 v3, 0x0
    const/4 v4, -0x1
    if-gt v4, p0, :cond_1
    if-ge p0, v4, :cond_0
    const/4 v4, 0x2
    :try_start_0
    invoke-static {v4, p1}, LCleanupCopies;->mark(II)I
    move-result v4
    goto :goto_0
    :catchall_0
    move-exception p0
    goto :goto_2
    :cond_0
    move v4, p0
    goto :goto_0
    :cond_1
    move v4, v3
    :goto_0
    if-eqz v4, :cond_2
    goto :goto_1
    :cond_2
    const/4 v4, 0x1
    invoke-static {v4, p0}, LCleanupCopies;->mark(II)I
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    :goto_1
    :try_start_1
    invoke-static {v2, v1}, LCleanupCopies;->mark(II)I
    invoke-static {v0, p1}, LCleanupCopies;->mark(II)I
    goto :goto_3
    :goto_2
    invoke-static {v2, v1}, LCleanupCopies;->mark(II)I
    invoke-static {v0, p1}, LCleanupCopies;->mark(II)I
    throw p0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :catch_0
    move-exception p0
    :goto_3
    return v3
.end method
