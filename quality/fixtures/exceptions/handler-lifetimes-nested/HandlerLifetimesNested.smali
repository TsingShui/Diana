.class public final LHandlerLifetimesNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static commit(II)I
    .locals 4
    add-int/lit8 v0, p0, 0x2
    const/4 v1, 0x5
    const/4 v2, 0x0
    :try_start_0
    invoke-static {v1, v2}, LHandlerLifetimesNested;->mark(II)I
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    not-int p0, v0
    move v3, v0
    move v0, p0
    move p0, v3
    goto :goto_0
    :catch_0
    move-exception v1
    const/16 v1, 0x8
    invoke-static {v1, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result v1
    xor-int/lit8 v1, v1, 0x1
    add-int/2addr p1, v1
    :goto_0
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
.end method

.method public static relay(II)I
    .locals 5
    const/4 v0, 0x2
    const/4 v1, 0x0
    if-gt p1, p0, :cond_0
    :try_start_0
    invoke-static {v0, v1}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    sub-int/2addr p1, p0
    goto :goto_0
    :catch_0
    move-exception v2
    const/4 v2, 0x1
    invoke-static {v2, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v3
    xor-int/2addr v3, v2
    const/16 v4, 0x8
    invoke-static {v4, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    mul-int/2addr v3, p0
    const/16 p0, 0xb
    invoke-static {p0, v2}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    xor-int/2addr p0, p1
    xor-int/2addr p0, v3
    xor-int/2addr p0, v1
    goto :goto_1
    :cond_0
    :goto_0
    xor-int p0, v1, p1
    :goto_1
    invoke-static {v0, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    const/4 v0, 0x3
    invoke-static {v0, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
.end method

.method public static once(II)I
    .locals 5
    xor-int v0, p0, p1
    const/4 v1, 0x1
    if-ge v0, p1, :cond_0
    const/4 v2, 0x7
    :try_start_0
    invoke-static {v2, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result v2
    const/16 v3, 0x8
    invoke-static {v3, v2}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    goto :goto_0
    :cond_0
    const/16 v2, 0xa
    const/4 v3, -0x1
    invoke-static {v2, v3}, LHandlerLifetimesNested;->mark(II)I
    move-result p1
    add-int/2addr p1, v0
    :goto_0
    const/16 v2, 0xb
    invoke-static {v2, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result v2
    if-eq p0, v0, :cond_1
    const/16 v3, 0xd
    const/4 v4, 0x3
    invoke-static {v3, v4}, LHandlerLifetimesNested;->mark(II)I
    move-result v1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    :cond_1
    xor-int/2addr v1, v2
    add-int/2addr p1, v1
    goto :goto_1
    :catch_0
    move-exception v0
    const/16 v0, 0xe
    invoke-static {v0, v1}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    :goto_1
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method

.method public static protectedRead(II)I
    .locals 4
    xor-int v0, p0, p1
    const/4 v1, 0x6
    if-lt p1, p0, :cond_0
    const/4 v2, 0x4
    :try_start_0
    invoke-static {v2, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v2
    xor-int/2addr p1, v2
    goto :goto_0
    :cond_0
    const/4 v2, 0x5
    const/4 v3, 0x3
    invoke-static {v2, v3}, LHandlerLifetimesNested;->mark(II)I
    move-result v2
    add-int/2addr v2, p0
    add-int/2addr p0, v2
    :goto_0
    const/4 v2, 0x1
    invoke-static {v2, v0}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    const/4 v2, 0x2
    invoke-static {v2, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result p1
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/2addr v0, p1
    invoke-static {v1, p0}, LHandlerLifetimesNested;->mark(II)I
    return v0
    :catchall_0
    move-exception p1
    invoke-static {v1, p0}, LHandlerLifetimesNested;->mark(II)I
    throw p1
.end method

.method public static landing(II)I
    .locals 5
    const/4 v0, -0x1
    const/16 v1, 0x8
    const/4 v2, 0x6
    const/4 v3, 0x7
    const/4 v4, 0x1
    if-lt p0, v0, :cond_1
    if-lt p1, v4, :cond_0
    const/4 v0, 0x4
    :try_start_0
    invoke-static {v0, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    goto :goto_0
    :cond_0
    move v0, p1
    :goto_0
    xor-int/2addr v0, p1
    goto :goto_1
    :cond_1
    const/4 v0, 0x5
    invoke-static {v0, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_1
    move v0, p1
    :goto_1
    :try_start_1
    invoke-static {v4, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    const/4 v4, 0x2
    invoke-static {v4, v0}, LHandlerLifetimesNested;->mark(II)I
    move-result v4
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    add-int/2addr p0, v4
    invoke-static {v2, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result p1
    invoke-static {v3, p1}, LHandlerLifetimesNested;->mark(II)I
    invoke-static {v1, v0}, LHandlerLifetimesNested;->mark(II)I
    return p0
    :catchall_0
    move-exception p0
    goto :goto_2
    :catchall_1
    move-exception p0
    move v0, p1
    :goto_2
    invoke-static {v2, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result p1
    invoke-static {v3, p1}, LHandlerLifetimesNested;->mark(II)I
    invoke-static {v1, v0}, LHandlerLifetimesNested;->mark(II)I
    throw p0
.end method

.method public static throwingJoin(II)I
    .locals 4
    if-lez p1, :cond_0
    const/4 v0, 0x7
    const/4 v1, 0x1
    :try_start_0
    invoke-static {v0, v1}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    goto :goto_0
    :cond_0
    const/16 v0, 0x8
    invoke-static {v0, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    add-int/2addr p0, v0
    move v0, p1
    :goto_0
    if-ne v0, p1, :cond_1
    const/16 v1, 0xa
    :try_start_1
    invoke-static {v1, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v1
    goto :goto_1
    :cond_1
    const/16 v1, 0xb
    invoke-static {v1, v0}, LHandlerLifetimesNested;->mark(II)I
    move-result v1
    :goto_1
    const/16 v2, 0xc
    const/4 v3, 0x3
    invoke-static {v2, v3}, LHandlerLifetimesNested;->mark(II)I
    move-result v2
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    sub-int/2addr v2, p0
    mul-int/2addr v1, v2
    goto :goto_3
    :catch_0
    move-exception v1
    goto :goto_2
    :catch_1
    move-exception v0
    move v0, p1
    :goto_2
    move v1, p0
    :goto_3
    add-int/2addr v1, p1
    add-int/2addr v1, v0
    return v1
.end method

.method public static snapshot(II)I
    .locals 4
    const/4 v0, 0x3
    :try_start_0
    invoke-static {v0, v0}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    if-le v0, p0, :cond_1
    if-gt p0, p1, :cond_0
    goto :goto_0
    :cond_0
    add-int v0, p1, p1
    move v3, v0
    move v0, p1
    move p1, v3
    goto :goto_1
    :cond_1
    :goto_0
    const/4 v0, 0x4
    invoke-static {v0, p1}, LHandlerLifetimesNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    add-int/2addr v0, p1
    :goto_1
    add-int/lit8 v1, p1, -0x1
    const/16 v2, 0x9
    :try_start_1
    invoke-static {v2, v1}, LHandlerLifetimesNested;->mark(II)I
    move-result v1
    const/4 v2, 0x6
    invoke-static {v2, v1}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    goto :goto_3
    :catch_0
    move-exception v1
    move v3, v0
    move v0, p1
    move p1, v3
    goto :goto_2
    :catch_1
    move-exception v0
    move v0, p1
    :goto_2
    const/4 v1, 0x7
    invoke-static {v1, p0}, LHandlerLifetimesNested;->mark(II)I
    move-result p0
    move v3, v0
    move v0, p1
    move p1, v3
    :goto_3
    xor-int/2addr p0, p1
    sub-int/2addr p0, v0
    return p0
.end method
