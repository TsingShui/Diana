.class public final LCleanupCopiesNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static pending(II)I
    .locals 6
    const/4 v0, 0x0
    const/4 v1, -0x1
    const/4 v2, 0x3
    :try_start_0
    invoke-static {v2, v0}, LCleanupCopiesNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    xor-int/2addr v0, p1
    sub-int/2addr v0, p1
    const/16 v3, 0xc
    const/4 v4, 0x4
    if-ge v0, p1, :cond_1
    const/16 v5, 0x8
    :try_start_1
    invoke-static {v5, v2}, LCleanupCopiesNested;->mark(II)I
    move-result v2
    if-le v2, p0, :cond_0
    goto :goto_0
    :cond_0
    const/16 p0, 0xb
    invoke-static {p0, p1}, LCleanupCopiesNested;->mark(II)I
    goto :goto_1
    :cond_1
    :goto_0
    const/16 p0, 0x9
    invoke-static {p0, v1}, LCleanupCopiesNested;->mark(II)I
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :goto_1
    :try_start_2
    invoke-static {v4, v0}, LCleanupCopiesNested;->mark(II)I
    invoke-static {v3, v0}, LCleanupCopiesNested;->mark(II)I
    goto :goto_3
    :catchall_0
    move-exception p0
    invoke-static {v4, v0}, LCleanupCopiesNested;->mark(II)I
    invoke-static {v3, v0}, LCleanupCopiesNested;->mark(II)I
    throw p0
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception p0
    move p1, v0
    goto :goto_2
    :catch_1
    move-exception p0
    :goto_2
    const/16 p0, 0xd
    invoke-static {p0, v1}, LCleanupCopiesNested;->mark(II)I
    move v0, p1
    :goto_3
    return v0
.end method

.method public static paired(II)I
    .locals 4
    const/4 v0, 0x0
    move v1, v0
    move v0, p1
    move p1, p0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_1
    const/4 v2, 0x7
    const/4 v3, 0x1
    :try_start_0
    invoke-static {v2, p0}, LCleanupCopiesNested;->mark(II)I
    move-result v2
    xor-int/2addr v0, v2
    if-lt p0, p1, :cond_0
    const/16 v2, 0xe
    invoke-static {v2, p0}, LCleanupCopiesNested;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    move v3, v0
    :cond_0
    move v0, v3
    goto :goto_1
    :catch_0
    move-exception p1
    move p1, v3
    :goto_1
    const/16 v2, 0x9
    invoke-static {v2, p1}, LCleanupCopiesNested;->mark(II)I
    move-result p1
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_1
    return v0
.end method

.method public static offset(II)I
    .locals 6
    const/4 v0, 0x0
    move v1, p1
    move v2, v0
    move p1, p0
    :goto_0
    const/4 v3, 0x3
    if-ge v2, v3, :cond_2
    const/4 v3, 0x7
    const/4 v4, 0x1
    :try_start_0
    invoke-static {v3, p0}, LCleanupCopiesNested;->mark(II)I
    move-result v3
    xor-int/2addr v1, v3
    if-lt p0, p1, :cond_0
    const/16 v3, 0xe
    invoke-static {v3, p0}, LCleanupCopiesNested;->mark(II)I
    move-result v3
    const/16 v5, 0xf
    invoke-static {v5, v3}, LCleanupCopiesNested;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    move v4, v1
    :cond_0
    move v1, v4
    goto :goto_1
    :catch_0
    move-exception p1
    move p1, v4
    :goto_1
    if-eq p0, p1, :cond_1
    const/16 v3, 0x9
    invoke-static {v3, p1}, LCleanupCopiesNested;->mark(II)I
    move-result p1
    goto :goto_2
    :cond_1
    const/16 p1, 0xa
    invoke-static {p1, v0}, LCleanupCopiesNested;->mark(II)I
    move-result p1
    :goto_2
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_2
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 v1, v1, 0x2
    add-int/2addr p0, v1
    add-int/2addr p0, p1
    return p0
.end method

.method public static dispatch(II)I
    .locals 6
    mul-int/lit8 v0, p0, 0x0
    add-int/2addr p0, v0
    const/16 v0, 0xe
    const/4 v1, 0x5
    const/4 v2, 0x6
    const/4 v3, 0x7
    const/4 v4, 0x3
    if-gt p0, p1, :cond_0
    const/16 v5, 0xb
    :try_start_0
    invoke-static {v5, p1}, LCleanupCopiesNested;->mark(II)I
    move-result v5
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    sub-int/2addr p0, v5
    goto :goto_0
    :catchall_0
    move-exception v5
    :try_start_1
    invoke-static {v1, v4}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    invoke-static {v2, v1}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    invoke-static {v3, v1}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_1
    sub-int v1, p1, v1
    :try_start_2
    invoke-static {v0, p1}, LCleanupCopiesNested;->mark(II)I
    throw v5
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :cond_0
    :goto_0
    :try_start_3
    invoke-static {v1, v4}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    invoke-static {v2, v1}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    invoke-static {v3, v1}, LCleanupCopiesNested;->mark(II)I
    move-result v1
    :try_end_3
    .catch Ljava/lang/IllegalArgumentException; {:try_start_3 .. :try_end_3} :catch_1
    sub-int v1, p1, v1
    :try_start_4
    invoke-static {v0, p1}, LCleanupCopiesNested;->mark(II)I
    :try_end_4
    .catch Ljava/lang/IllegalArgumentException; {:try_start_4 .. :try_end_4} :catch_0
    goto :goto_2
    :catch_0
    move-exception v0
    goto :goto_1
    :catch_1
    move-exception v0
    move v1, p1
    :goto_1
    add-int/2addr v1, v4
    :goto_2
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 v1, v1, 0x2
    add-int/2addr p0, v1
    add-int/2addr p0, p1
    return p0
.end method

.method public static sharedEntry(II)I
    .locals 8
    xor-int v0, p0, p1
    const/16 v1, 0xf
    const/16 v2, 0x8
    const/4 v3, 0x0
    const/4 v4, 0x3
    const/4 v5, 0x1
    const/4 v6, -0x1
    if-gt v6, v0, :cond_1
    if-le p1, v0, :cond_0
    if-ge v0, v6, :cond_0
    const/4 v7, 0x2
    :try_start_0
    invoke-static {v7, p1}, LCleanupCopiesNested;->mark(II)I
    move-result v7
    goto :goto_0
    :cond_0
    invoke-static {v4, v0}, LCleanupCopiesNested;->mark(II)I
    move-result v7
    goto :goto_0
    :cond_1
    const/4 v7, 0x5
    invoke-static {v7, v3}, LCleanupCopiesNested;->mark(II)I
    move-result v7
    :goto_0
    if-eq v7, v6, :cond_2
    move p0, v6
    goto :goto_1
    :cond_2
    invoke-static {v5, v0}, LCleanupCopiesNested;->mark(II)I
    move-result p0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/2addr p0, v5
    xor-int/2addr p0, v5
    :goto_1
    :try_start_1
    invoke-static {v2, v4}, LCleanupCopiesNested;->mark(II)I
    move-result v0
    sub-int/2addr p0, v0
    invoke-static {v1, p1}, LCleanupCopiesNested;->mark(II)I
    goto :goto_2
    :catchall_0
    move-exception v0
    invoke-static {v2, v4}, LCleanupCopiesNested;->mark(II)I
    move-result v2
    sub-int/2addr p0, v2
    invoke-static {v1, p1}, LCleanupCopiesNested;->mark(II)I
    throw v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :catch_0
    move-exception p1
    xor-int/2addr p0, v3
    :goto_2
    const/4 p1, 0x4
    invoke-static {v5, p0}, LCleanupCopiesNested;->mark(II)I
    move-result p0
    invoke-static {p1, p0}, LCleanupCopiesNested;->mark(II)I
    move-result p0
    return p0
.end method
