.class public final LCleanupResultsNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static capture(II)I
    .locals 2
    const/4 p0, 0x4
    :try_start_0
    invoke-static {p0, p1}, LCleanupResultsNested;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    const/4 v0, 0x5
    const/16 v1, 0xa
    :try_start_1
    invoke-static {v0, p1}, LCleanupResultsNested;->mark(II)I
    move-result p1
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :try_start_2
    invoke-static {v1, p0}, LCleanupResultsNested;->mark(II)I
    goto :goto_0
    :catchall_0
    move-exception v0
    invoke-static {v1, p0}, LCleanupResultsNested;->mark(II)I
    throw v0
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception p0
    const/16 p0, 0xb
    invoke-static {p0, p1}, LCleanupResultsNested;->mark(II)I
    :goto_0
    const/4 p0, 0x0
    return p0
.end method

.method public static adapter(II)I
    .locals 4
    const/4 v0, 0x4
    :try_start_0
    invoke-static {v0, p1}, LCleanupResultsNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    const/4 v1, 0x5
    mul-int v2, p1, p1
    const/16 v3, 0xa
    :try_start_1
    invoke-static {v1, v2}, LCleanupResultsNested;->mark(II)I
    move-result p1
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :try_start_2
    invoke-static {v3, v0}, LCleanupResultsNested;->mark(II)I
    goto :goto_1
    :catchall_0
    move-exception v1
    invoke-static {v3, v0}, LCleanupResultsNested;->mark(II)I
    throw v1
    :try_end_2
    .catch Ljava/lang/IllegalArgumentException; {:try_start_2 .. :try_end_2} :catch_0
    :catch_0
    move-exception v1
    goto :goto_0
    :catch_1
    move-exception v0
    move v0, p0
    :goto_0
    const/16 v1, 0xb
    invoke-static {v1, p1}, LCleanupResultsNested;->mark(II)I
    move-result v1
    sub-int/2addr p0, v1
    :goto_1
    mul-int/lit8 v0, v0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr v0, p1
    add-int/2addr v0, p0
    return v0
.end method

.method public static split(II)I
    .locals 7
    const/4 v0, 0x5
    :try_start_0
    invoke-static {v0, p1}, LCleanupResultsNested;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_3
    const/4 v0, 0x6
    const/4 v1, 0x1
    const/16 v2, 0x11
    const/4 v3, 0x3
    const/4 v4, 0x0
    const/16 v5, 0xa
    :try_start_1
    invoke-static {v0, v1}, LCleanupResultsNested;->mark(II)I
    move-result v0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_1
    add-int/2addr v0, p0
    const/16 p0, 0xe
    :try_start_2
    invoke-static {p0, p1}, LCleanupResultsNested;->mark(II)I
    move-result p0
    :try_end_2
    .catchall {:try_start_2 .. :try_end_2} :catchall_0
    sub-int p0, v0, p0
    if-eq p1, p0, :cond_0
    goto :goto_0
    :cond_0
    :try_start_3
    invoke-static {v5, v4}, LCleanupResultsNested;->mark(II)I
    move-result v3
    :try_end_3
    .catch Ljava/lang/IllegalArgumentException; {:try_start_3 .. :try_end_3} :catch_3
    :goto_0
    add-int/2addr v3, p1
    :try_start_4
    invoke-static {v2, p1}, LCleanupResultsNested;->mark(II)I
    :try_end_4
    .catch Ljava/lang/IllegalArgumentException; {:try_start_4 .. :try_end_4} :catch_0
    goto :goto_4
    :catch_0
    move-exception v0
    goto :goto_4
    :catchall_0
    move-exception p0
    goto :goto_1
    :catchall_1
    move-exception v0
    move-object v6, v0
    move v0, p0
    move-object p0, v6
    :goto_1
    if-eq p1, v0, :cond_1
    goto :goto_2
    :cond_1
    :try_start_5
    invoke-static {v5, v4}, LCleanupResultsNested;->mark(II)I
    move-result v3
    :try_end_5
    .catch Ljava/lang/IllegalArgumentException; {:try_start_5 .. :try_end_5} :catch_2
    :goto_2
    add-int/2addr v3, p1
    :try_start_6
    invoke-static {v2, p1}, LCleanupResultsNested;->mark(II)I
    throw p0
    :try_end_6
    .catch Ljava/lang/IllegalArgumentException; {:try_start_6 .. :try_end_6} :catch_1
    :catch_1
    move-exception p0
    goto :goto_3
    :catch_2
    move-exception p0
    move v3, p1
    :goto_3
    move p0, v0
    goto :goto_4
    :catch_3
    move-exception v0
    move v3, p1
    :goto_4
    add-int/2addr p0, v3
    add-int/2addr p0, p1
    return p0
.end method

.method public static suffix(II)I
    .locals 7
    xor-int v0, p0, p1
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    const/4 v3, 0x7
    const/16 v4, 0x10
    const/4 v5, 0x3
    if-ge v2, v5, :cond_3
    const/16 v6, 0xd
    :try_start_0
    invoke-static {v6, v0}, LCleanupResultsNested;->mark(II)I
    move-result v6
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    sub-int/2addr p1, v6
    if-eq p0, v5, :cond_0
    goto :goto_2
    :cond_0
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :catchall_0
    move-exception v1
    if-ge p1, v0, :cond_2
    if-lez p0, :cond_1
    goto :goto_1
    :cond_1
    invoke-static {v3, p1}, LCleanupResultsNested;->mark(II)I
    :cond_2
    :goto_1
    invoke-static {v4, v0}, LCleanupResultsNested;->mark(II)I
    throw v1
    :cond_3
    :goto_2
    if-ge p1, v0, :cond_5
    if-lez p0, :cond_4
    goto :goto_3
    :cond_4
    invoke-static {v3, p1}, LCleanupResultsNested;->mark(II)I
    :cond_5
    :goto_3
    invoke-static {v4, v0}, LCleanupResultsNested;->mark(II)I
    return v1
.end method
