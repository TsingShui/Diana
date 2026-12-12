.class public final LHandlerLifetimes;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static commit(II)I
    .locals 3
    const/4 v0, 0x2
    :try_start_0
    invoke-static {v0, p1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    xor-int/lit8 v0, v0, 0x0
    xor-int/2addr v0, p1
    sub-int/2addr p0, p1
    move v2, v0
    move v0, p1
    move p1, v2
    goto :goto_0
    :catch_0
    move-exception v0
    const/16 v0, 0x9
    const/4 v1, 0x1
    invoke-static {v0, v1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    xor-int/2addr v0, p1
    :goto_0
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
.end method

.method public static snapshot(II)I
    .locals 4
    const/4 v0, 0x3
    :try_start_0
    invoke-static {v0, v0}, LHandlerLifetimes;->mark(II)I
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
    invoke-static {v0, p1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    mul-int/lit8 v0, v0, 0x1
    add-int/2addr v0, p1
    :goto_1
    add-int/lit8 v1, p1, -0x1
    const/4 v2, 0x6
    :try_start_1
    invoke-static {v2, v1}, LHandlerLifetimes;->mark(II)I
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
    invoke-static {v1, p0}, LHandlerLifetimes;->mark(II)I
    move-result p0
    move v3, v0
    move v0, p1
    move p1, v3
    :goto_3
    xor-int/2addr p0, p1
    sub-int/2addr p0, v0
    return p0
.end method

.method public static relay(II)I
    .locals 2
    const/4 p0, 0x0
    if-eqz p1, :cond_0
    const/4 v0, 0x1
    const/4 v1, 0x3
    :try_start_0
    invoke-static {v0, v1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    mul-int/2addr v0, p1
    add-int/lit8 p1, v0, 0x0
    goto :goto_0
    :catch_0
    move-exception v0
    goto :goto_1
    :cond_0
    :goto_0
    xor-int/2addr p0, p1
    :goto_1
    const/4 v0, 0x2
    invoke-static {v0, p0}, LHandlerLifetimes;->mark(II)I
    move-result p0
    add-int/2addr p0, p1
    return p0
.end method

.method public static once(II)I
    .locals 2
    xor-int v0, p0, p1
    if-ne p0, v0, :cond_0
    const/4 v1, 0x3
    if-eq v0, v1, :cond_1
    :cond_0
    const/4 v1, 0x4
    :try_start_0
    invoke-static {v1, v0}, LHandlerLifetimes;->mark(II)I
    move-result v1
    add-int/2addr p0, v1
    :cond_1
    const/4 v1, 0x7
    invoke-static {v1, p0}, LHandlerLifetimes;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    mul-int/lit8 v0, v0, -0x1
    goto :goto_0
    :catch_0
    move-exception p0
    move p0, p1
    :goto_0
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method

.method public static protectedRead(II)I
    .locals 3
    const/4 v0, -0x1
    if-lt v0, p0, :cond_0
    const/4 v0, 0x3
    :try_start_0
    invoke-static {v0, p0}, LHandlerLifetimes;->mark(II)I
    move-result v0
    const/4 v1, 0x4
    invoke-static {v1, v0}, LHandlerLifetimes;->mark(II)I
    move-result v0
    sub-int v0, p1, v0
    goto :goto_0
    :cond_0
    const/4 v0, 0x5
    invoke-static {v0, p1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    add-int/2addr v0, p1
    move v2, v0
    move v0, p1
    move p1, v2
    :goto_0
    if-ge p0, p1, :cond_1
    goto :goto_2
    :cond_1
    const/16 v1, 0x8
    :try_start_1
    invoke-static {v1, p1}, LHandlerLifetimes;->mark(II)I
    move-result p1
    const/16 v1, 0x9
    invoke-static {v1, p1}, LHandlerLifetimes;->mark(II)I
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    goto :goto_2
    :catch_0
    move-exception p1
    move p1, v0
    goto :goto_1
    :catch_1
    move-exception v0
    :goto_1
    const/16 v0, 0xa
    invoke-static {v0, p0}, LHandlerLifetimes;->mark(II)I
    move v0, p1
    :goto_2
    return v0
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
    invoke-static {v0, p1}, LHandlerLifetimes;->mark(II)I
    move-result v0
    goto :goto_0
    :cond_0
    move v0, p1
    :goto_0
    xor-int/2addr v0, p1
    goto :goto_1
    :cond_1
    const/4 v0, 0x5
    invoke-static {v0, p0}, LHandlerLifetimes;->mark(II)I
    move-result p0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_1
    move v0, p1
    :goto_1
    :try_start_1
    invoke-static {v4, p0}, LHandlerLifetimes;->mark(II)I
    move-result p0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    invoke-static {v2, p1}, LHandlerLifetimes;->mark(II)I
    move-result p1
    invoke-static {v3, p1}, LHandlerLifetimes;->mark(II)I
    invoke-static {v1, v0}, LHandlerLifetimes;->mark(II)I
    return p0
    :catchall_0
    move-exception p0
    goto :goto_2
    :catchall_1
    move-exception p0
    move v0, p1
    :goto_2
    invoke-static {v2, p1}, LHandlerLifetimes;->mark(II)I
    move-result p1
    invoke-static {v3, p1}, LHandlerLifetimes;->mark(II)I
    invoke-static {v1, v0}, LHandlerLifetimes;->mark(II)I
    throw p0
.end method
