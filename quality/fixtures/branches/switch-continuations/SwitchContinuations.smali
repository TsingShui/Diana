.class public final LSwitchContinuations;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static oldWord(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    and-int/lit8 v1, p1, 0x3
    packed-switch v1, :pswitch_data_0
    goto :goto_0
    :pswitch_0
    const/4 v1, 0x5
    invoke-static {v1, p1}, LSwitchContinuations;->mark(II)I
    move-result p1
    const/4 v1, 0x6
    const/4 v2, -0x1
    invoke-static {v1, v2}, LSwitchContinuations;->mark(II)I
    move-result v1
    add-int/2addr p1, v1
    add-int/2addr p0, p1
    :pswitch_1
    const/4 p1, 0x7
    invoke-static {p1, p0}, LSwitchContinuations;->mark(II)I
    move-result p1
    const/16 v1, 0xb
    invoke-static {v1, p1}, LSwitchContinuations;->mark(II)I
    move-result v1
    if-ne v1, p0, :cond_0
    goto :goto_1
    :cond_0
    :pswitch_2
    const/16 v1, 0x8
    invoke-static {v1, p0}, LSwitchContinuations;->mark(II)I
    move-result v1
    xor-int/2addr p1, v1
    :goto_0
    const/16 v1, 0xd
    invoke-static {v1, p1}, LSwitchContinuations;->mark(II)I
    move-result v1
    sub-int/2addr p0, v1
    :goto_1
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_0
        :pswitch_1
        :pswitch_2
    .end packed-switch
.end method

.method public static rotate(II)I
    .locals 4
    and-int/lit8 v0, p0, 0x3
    const/4 v1, 0x1
    const/4 v2, 0x0
    const/4 v3, 0x3
    packed-switch v0, :pswitch_data_0
    move p1, p0
    goto :goto_1
    :pswitch_0
    move p1, p0
    goto :goto_0
    :pswitch_1
    invoke-static {v3, v2}, LSwitchContinuations;->mark(II)I
    move-result p0
    :pswitch_2
    if-ge p1, p0, :cond_0
    if-ne p1, v3, :cond_0
    goto :goto_2
    :cond_0
    move p1, p0
    move p0, v2
    :goto_0
    const/4 v0, 0x4
    invoke-static {v0, p0}, LSwitchContinuations;->mark(II)I
    :goto_1
    if-gtz p0, :cond_1
    if-lt p1, v1, :cond_1
    const/16 v0, 0x8
    invoke-static {v0, p0}, LSwitchContinuations;->mark(II)I
    :cond_1
    move p0, p1
    :goto_2
    invoke-static {v1, p0}, LSwitchContinuations;->mark(II)I
    move-result p0
    return p0
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_1
        :pswitch_2
        :pswitch_0
    .end packed-switch
.end method

.method public static beforeUpdate(II)I
    .locals 3
    xor-int v0, p0, p1
    and-int/lit8 v1, p1, 0x3
    const/4 v2, 0x1
    packed-switch v1, :pswitch_data_0
    goto :goto_0
    :pswitch_0
    const/4 p0, 0x4
    invoke-static {p0, v2}, LSwitchContinuations;->mark(II)I
    move-result p0
    :pswitch_1
    add-int/lit8 p0, p0, -0x1
    if-gt v0, p0, :cond_0
    if-eq p0, v2, :cond_0
    goto :goto_1
    :cond_0
    :pswitch_2
    const/4 p0, 0x5
    const/4 v0, 0x3
    invoke-static {p0, v0}, LSwitchContinuations;->mark(II)I
    move-result p0
    not-int p0, p0
    sub-int/2addr p1, p0
    :goto_0
    const/16 p0, 0x8
    invoke-static {p0, v2}, LSwitchContinuations;->mark(II)I
    :goto_1
    invoke-static {v2, p1}, LSwitchContinuations;->mark(II)I
    move-result p0
    return p0
    nop
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_0
        :pswitch_1
        :pswitch_2
    .end packed-switch
.end method

.method public static nestedJoin(II)I
    .locals 4
    const/4 v0, 0x1
    invoke-static {v0, p1}, LSwitchContinuations;->mark(II)I
    move-result v0
    const/4 v1, 0x0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_1
    and-int/lit8 v3, p0, 0x3
    packed-switch v3, :pswitch_data_0
    xor-int/2addr p1, p0
    goto :goto_1
    :pswitch_0
    add-int/lit8 p0, p0, 0x1
    goto :goto_3
    :pswitch_1
    const/4 v3, 0x2
    invoke-static {v3, p1}, LSwitchContinuations;->mark(II)I
    move-result v3
    add-int/2addr p0, v3
    :goto_1
    const/4 v3, 0x7
    :try_start_0
    invoke-static {v3, v2}, LSwitchContinuations;->mark(II)I
    move-result v2
    xor-int/2addr p1, v2
    if-ge v0, p1, :cond_0
    const/16 v0, 0xb
    const/4 v2, -0x1
    invoke-static {v0, v2}, LSwitchContinuations;->mark(II)I
    move-result v0
    add-int/2addr v0, v2
    const/16 v2, 0xc
    invoke-static {v2, v0}, LSwitchContinuations;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_2
    :catch_0
    move-exception v0
    :cond_0
    move v0, p0
    :goto_2
    add-int/2addr v0, p1
    :goto_3
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_1
    const/4 p0, 0x5
    invoke-static {p0, v0}, LSwitchContinuations;->mark(II)I
    move-result p0
    const/4 v0, 0x6
    invoke-static {v0, p1}, LSwitchContinuations;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
    :pswitch_data_0
    .packed-switch 0x0
        :pswitch_1
        :pswitch_0
    .end packed-switch
.end method
