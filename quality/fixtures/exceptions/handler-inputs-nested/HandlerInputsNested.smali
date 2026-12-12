.class public final LHandlerInputsNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static observe(II)I
    .locals 5
    const/16 v0, 0xa
    const/16 v1, 0xd
    const/4 v2, -0x1
    :try_start_0
    invoke-static {v0, p0}, LHandlerInputsNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/2addr v0, p0
    const/16 v3, 0xb
    :try_start_1
    invoke-static {v3, v0}, LHandlerInputsNested;->mark(II)I
    move-result v3
    const/4 v4, 0x3
    if-ge v3, v4, :cond_0
    const/16 v3, 0xc
    invoke-static {v3, v2}, LHandlerInputsNested;->mark(II)I
    move-result v4
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :cond_0
    sub-int/2addr p0, v4
    goto :goto_1
    :catch_0
    move-exception p1
    goto :goto_0
    :catchall_0
    move-exception p0
    invoke-static {v1, p1}, LHandlerInputsNested;->mark(II)I
    throw p0
    :catch_1
    move-exception p1
    move v0, p0
    :goto_0
    move p1, v2
    :goto_1
    invoke-static {v1, p1}, LHandlerInputsNested;->mark(II)I
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
.end method

.method public static pending(II)I
    .locals 4
    add-int/lit8 v0, p0, 0x2
    xor-int/2addr p0, p1
    const/16 v1, 0xa
    const/4 v2, 0x6
    if-ne p1, p0, :cond_0
    :goto_0
    invoke-static {v2, p0}, LHandlerInputsNested;->mark(II)I
    invoke-static {v1, p1}, LHandlerInputsNested;->mark(II)I
    return v0
    :cond_0
    const/16 v3, 0x8
    :try_start_0
    invoke-static {v3, p0}, LHandlerInputsNested;->mark(II)I
    move-result p0
    const/4 v3, 0x0
    if-gt p0, v0, :cond_1
    move p0, p1
    goto :goto_1
    :cond_1
    move p0, v3
    :goto_1
    const/4 v0, 0x1
    invoke-static {v0, v3}, LHandlerInputsNested;->mark(II)I
    move-result v0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    goto :goto_0
    :catchall_0
    move-exception v0
    invoke-static {v2, p0}, LHandlerInputsNested;->mark(II)I
    invoke-static {v1, p1}, LHandlerInputsNested;->mark(II)I
    throw v0
.end method

.method public static arm(II)I
    .locals 2
    const/4 v0, 0x1
    if-ge p0, v0, :cond_0
    const/4 v0, 0x7
    :try_start_0
    invoke-static {v0, p1}, LHandlerInputsNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_0
    :catch_0
    move-exception v0
    move v0, p1
    goto :goto_1
    :cond_0
    :goto_0
    const/16 v1, 0x9
    :try_start_1
    invoke-static {v1, p1}, LHandlerInputsNested;->mark(II)I
    move-result v1
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_1
    sub-int/2addr p0, v1
    goto :goto_2
    :catch_1
    move-exception v1
    :goto_1
    const/16 v1, 0xb
    invoke-static {v1, v0}, LHandlerInputsNested;->mark(II)I
    :goto_2
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method
