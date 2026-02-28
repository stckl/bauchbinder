export const buildCss = (design) => {
  const line = (obj, key, prop, val) => {
    return `  ${prop}: ${val};\n`;
  };

  const cssProp = (prop, value, unit) => {
      if (typeof value === 'number' && !isNaN(value)) {
          return `  ${prop}: ${value}${unit};\n`;
      }
      return '';
  };

  let css = ".bauchbinde {\n";
  css += "  display: flex;\n";

  if (design.container) {
      const c = design.container;

      // Horizontal positioning
      const hasHorizontal = c.left.enabled || c.right.enabled || c.width.enabled;
      if (hasHorizontal) {
          if (c.left.enabled) css += cssProp('left', c.left.value, 'vw');
          if (c.right.enabled) css += cssProp('right', c.right.value, 'vw');
          if (c.width.enabled) css += cssProp('width', c.width.value, 'vw');
      } else {
          css += `  width: 100%;\n`;
          css += `  left: 0;\n`;
          css += `  right: 0;\n`;
      }

      // Vertical positioning
      if (c.top.enabled) css += cssProp('top', c.top.value, 'vh');
      if (c.bottom.enabled) css += cssProp('bottom', c.bottom.value, 'vh');
      if (c.height.enabled) css += cssProp('height', c.height.value, 'vh');
  } else {
      css += `  width: 100vw;\n`;
      css += `  left: 0;\n`;
      css += `  bottom: ${(design.white?.bottom || 0)}vh;\n`;
      css += `  height: 10vh;\n`;
  }

  css += `  justify-content: ${["flex-start", "center", "flex-end"][design.white.divalign || 0]};\n`;
  css += "}\n\n";

  css += ".bauchbinde-box {\n";
  const wProp = design.white.fixedWidth ? "width" : "min-width";
  css += line(design.white, 'width', wProp, (design.white.width || 10) + "vw");
  
  if (design.white.height > 0) {
    const hProp = design.white.fixedHeight ? "height" : "min-height";
    css += line(design.white, 'height', hProp, (design.white.height || 1) + "vh");
  }
  
  css += line(design.white, 'left', 'margin', "0 " + (design.white.left || 0) + "vw");
  css += line(design.white, 'color', 'background', design.white.color);
  css += line(design.white, 'borderradius', 'border-radius', (design.white.borderradius || 0) + "px");
  
  const pt = design.white.paddingTop ?? design.white.paddingv ?? 0;
  const pr = design.white.paddingRight ?? design.white.paddingh ?? 0;
  const pb = design.white.paddingBottom ?? design.white.paddingv ?? 0;
  const pl = design.white.paddingLeft ?? design.white.paddingh ?? 0;
  css += `  padding: ${pt}vh ${pr}vh ${pb}vh ${pl}vh;\n`;
  css += `  text-align: ${["left", "center", "right"][design.white.textalign || 0]};\n`;
  css += `  overflow: ${design.white.overflow || "hidden"};\n`;
  css += `  align-items: ${design.white.flexAlign || "center"};\n`;
  css += `  justify-content: ${design.white.flexJustify || "center"};\n`;
  css += line(design.white, 'flexGap', 'gap', (design.white.flexGap || 0) + "vh");
  css += line(design.white, 'borderStyle', 'border-style', design.white.borderStyle || "none");
  if (design.white.borderStyle && design.white.borderStyle !== 'none') {
    css += line(design.white, 'borderWidth', 'border-width', (design.white.borderWidth || 0) + "px");
    css += line(design.white, 'borderColor', 'border-color', design.white.borderColor || "#000000");
  }
  css += "}\n\n";

  const imgBlock = (sel, obj) => {
    let s = sel + " {\n";
    s += line(obj, 'height', 'height', (obj.height > 0 ? obj.height + "vh" : "auto"));
    s += line(obj, 'width', 'width', (obj.width > 0 ? obj.width + "vh" : "auto"));
    s += line(obj, 'radius', 'border-radius', (obj.radius || 0) + "px");
    s += line(obj, 'opacity', 'opacity', (obj.opacity || 1));
    s += line(obj, 'marginLeft', 'margin-left', (obj.marginLeft || 0) + "vh");
    s += line(obj, 'marginRight', 'margin-right', (obj.marginRight || 0) + "vh");
    
    if (obj.position && obj.position !== "static") {
      s += line(obj, 'position', 'position', obj.position);
      s += line(obj, 'x', 'left', (obj.x || 0) + "vw");
      s += line(obj, 'y', 'top', (obj.y || 0) + "vh");
    }
    s += "}\n\n";
    return s;
  };

  if (design.logoStyle) css += imgBlock(".logo", design.logoStyle);
  if (design.imageStyle) css += imgBlock(".image", design.imageStyle);
  
  if (design.layoutOrder) {
      design.layoutOrder.forEach((item, index) => {
        css += `${item.id} { order: ${index + 1}; align-self: ${item.alignSelf || "auto"}; }\n`;
      });
  }

  css += "\n.text {\n";
  css += `  overflow: ${design.white.textOverflow || "visible"};\n`;
  if (design.textStyle) {
      css += line(design.textStyle, 'marginTop', 'margin-top', (design.textStyle.marginTop || 0) + "vh");
      css += line(design.textStyle, 'marginRight', 'margin-right', (design.textStyle.marginRight || 0) + "vw");
      css += line(design.textStyle, 'marginBottom', 'margin-bottom', (design.textStyle.marginBottom || 0) + "vh");
      css += line(design.textStyle, 'marginLeft', 'margin-left', (design.textStyle.marginLeft || 0) + "vw");
      css += line(design.textStyle, 'borderStyle', 'border-style', design.textStyle.borderStyle || "none");
      if (design.textStyle.borderStyle && design.textStyle.borderStyle !== 'none') {
        css += line(design.textStyle, 'borderWidth', 'border-width', (design.textStyle.borderWidth || 0) + "px");
        css += line(design.textStyle, 'borderColor', 'border-color', design.textStyle.borderColor || "#000000");
      }
      css += line(design.textStyle, 'borderRadius', 'border-radius', (design.textStyle.borderRadius || 0) + "px");
  }
  css += "}\n\n";

  const textBlock = (sel, obj) => {
    let family = obj.fontfamily || "Helvetica, Arial, sans-serif";
    family = String(family).replace(/!important/g, "").replace(/['"]/g, "").trim();
    const formattedFamily = family.split(",").map(f => {
      f = f.trim();
      return (f.includes(" ") && !f.startsWith("\"")) ? `"${f}"` : f;
    }).join(", ");
    
    let s = sel + " {\n";
    s += line(obj, 'fontfamily', 'font-family', formattedFamily);
    s += line(obj, 'fontsize', 'font-size', (obj.fontsize || (sel === "h1" ? 5 : 3.7)) + "vh");
    s += line(obj, 'fontsize', 'line-height', (obj.fontsize || (sel === "h1" ? 5 : 3.7)) + "vh");
    s += line(obj, 'color', 'color', obj.color);
    s += line(obj, 'fontweight', 'font-weight', obj.fontweight || "normal");
    s += line(obj, 'italic', 'font-style', obj.italic ? "italic" : "normal");
    s += line(obj, 'texttransform', 'text-transform', obj.texttransform || "none");
    s += line(obj, 'fontvariant', 'font-variant', obj.fontvariant || "normal");
    s += line(obj, 'backgroundColor', 'background-color', obj.backgroundColor || "transparent");
    s += line(obj, 'borderRadius', 'border-radius', (obj.borderRadius || 0) + "px");
    s += line(obj, 'borderStyle', 'border-style', obj.borderStyle || "none");
    if (obj.borderStyle && obj.borderStyle !== 'none') {
      s += line(obj, 'borderWidth', 'border-width', (obj.borderWidth || 0) + "px");
      s += line(obj, 'borderColor', 'border-color', obj.borderColor || "#000000");
    }
    s += `  margin: ${(obj.marginTop || 0)}vh ${(obj.marginRight || 0)}vw ${(obj.marginBottom || 0)}vh ${(obj.marginLeft || 0)}vw;\n`;
    s += `  padding: ${obj.paddingTop || 0}vh ${obj.paddingRight || 0}vw ${obj.paddingBottom || 0}vh ${obj.paddingLeft || 0}vw;\n`;
    s += "}\n\n";
    return s;
  };

  if (design.h1) css += textBlock("h1", design.h1);
  if (design.h2) css += textBlock("h2", design.h2);
  return css;
};

export const parseCssToProperties = (css, design, manualFonts = null) => {
    if (!css || !design) return;

    // Helper to extract value from CSS text, testing multiple selector variants
    const extractValue = (selectors, prop) => {
        if (!Array.isArray(selectors)) selectors = [selectors];
        
        for (const selector of selectors) {
            // Escape special chars except the ones we might want to keep for flexibility
            const escapedSelector = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
            // Try different variations of the selector as it might be written in CSS
            const variants = [
                escapedSelector,
                'div' + escapedSelector,
                escapedSelector.replace('\\.bb-box', '\\.white'),
                escapedSelector.replace('\\.bauchbinde-box', '\\.white'),
                'div\\.bauchbinde\\s*>\\s*' + escapedSelector
            ];

            for (const variant of variants) {
                const blockMatch = css.match(new RegExp(variant + '\\s*{([^{}]*)}', 'i'));
                if (blockMatch) {
                    const block = blockMatch[1];
                    const propMatch = block.match(new RegExp(prop + '\\s*:\\s*([^;]+);?', 'i'));
                    if (propMatch) {
                        return propMatch[1].trim().replace(/['"]/g, '').replace(/!important/g, '').trim();
                    }
                }
            }
        }
        return null;
    };

    if (design.container) {
        const isZero = (v) => v && parseFloat(v) === 0;
        const is100 = (v) => v && (v === '100%' || parseFloat(v) === 100);

        ['left', 'right', 'width'].forEach(p => {
            const v = extractValue('.bauchbinde', p);
            if (v && v !== 'auto') {
                const isDefault = ((p === 'left' || p === 'right') && isZero(v)) || (p === 'width' && is100(v));
                if (!isDefault) {
                    design.container[p].value = parseFloat(v) || 0;
                    design.container[p].enabled = true;
                }
            }
        });

        ['top', 'bottom', 'height'].forEach(p => {
            const v = extractValue('.bauchbinde', p);
            if (v && v !== 'auto') {
                design.container[p].value = parseFloat(v) || 0;
                design.container[p].enabled = true;
            }
        });
    }

    const justify = extractValue('.bauchbinde', 'justify-content');
    if (justify) design.white.divalign = ['flex-start', 'center', 'flex-end'].indexOf(justify);

    const boxSelectors = ['.bauchbinde-box', '.bb-box', '.white'];
    
    const minWidth = extractValue(boxSelectors, 'min-width');
    const fixedWidth = extractValue(boxSelectors, 'width');
    if (minWidth) { design.white.width = parseFloat(minWidth); design.white.fixedWidth = false; }
    else if (fixedWidth) { design.white.width = parseFloat(fixedWidth); design.white.fixedWidth = true; }
    
    const minHeight = extractValue(boxSelectors, 'min-height');
    const fixedHeight = extractValue(boxSelectors, 'height');
    if (minHeight) { design.white.height = parseFloat(minHeight); design.white.fixedHeight = false; }
    else if (fixedHeight) { design.white.height = parseFloat(fixedHeight); design.white.fixedHeight = true; }

    const bg = extractValue(boxSelectors, 'background') || extractValue(boxSelectors, 'background-color');
    if (bg) design.white.color = bg;
    const radius = extractValue(boxSelectors, 'border-radius');
    if (radius) design.white.borderradius = parseFloat(radius);

    const bS = extractValue(boxSelectors, 'border-style');
    if (bS) design.white.borderStyle = bS;
    const bW = extractValue(boxSelectors, 'border-width');
    if (bW) design.white.borderWidth = parseFloat(bW);
    const bC = extractValue(boxSelectors, 'border-color');
    if (bC) design.white.borderColor = bC;
    
    // Check combined border shorthand
    const bComb = extractValue(boxSelectors, 'border');
    if (bComb) {
        const parts = bComb.split(' ');
        if (parts.length >= 3) {
            design.white.borderWidth = parseFloat(parts[0]);
            design.white.borderStyle = parts[1];
            design.white.borderColor = parts[2];
        }
    }

    const padding = extractValue(boxSelectors, 'padding');
    if (padding) {
        const parts = padding.split(/\s+/).map(p => parseFloat(p) || 0);
        if (parts.length === 1) {
            design.white.paddingTop = design.white.paddingRight = design.white.paddingBottom = design.white.paddingLeft = parts[0];
        } else if (parts.length === 2) {
            design.white.paddingTop = design.white.paddingBottom = parts[0];
            design.white.paddingRight = design.white.paddingLeft = parts[1];
        } else if (parts.length === 3) {
            design.white.paddingTop = parts[0];
            design.white.paddingRight = design.white.paddingLeft = parts[1];
            design.white.paddingBottom = parts[2];
        } else if (parts.length >= 4) {
            design.white.paddingTop = parts[0];
            design.white.paddingRight = parts[1];
            design.white.paddingBottom = parts[2];
            design.white.paddingLeft = parts[3];
        }
    }
    
    const overflow = extractValue(boxSelectors, 'overflow');
    if (overflow) design.white.overflow = overflow;
    const textOverflow = extractValue('.text', 'overflow');
    if (textOverflow) design.white.textOverflow = textOverflow;

    const tRad = extractValue('.text', 'border-radius');
    if (tRad && design.textStyle) design.textStyle.borderRadius = parseFloat(tRad);
    const tBS = extractValue('.text', 'border-style');
    if (tBS && design.textStyle) design.textStyle.borderStyle = tBS;
    const tBW = extractValue('.text', 'border-width');
    if (tBW && design.textStyle) design.textStyle.borderWidth = parseFloat(tBW);
    const tBC = extractValue('.text', 'border-color');
    if (tBC && design.textStyle) design.textStyle.borderColor = tBC;

    const tComb = extractValue('.text', 'border');
    if (tComb && design.textStyle) {
        const parts = tComb.split(' ');
        if (parts.length >= 3) {
            design.textStyle.borderWidth = parseFloat(parts[0]);
            design.textStyle.borderStyle = parts[1];
            design.textStyle.borderColor = parts[2];
        }
    }

    const mt = extractValue('.text', 'margin-top');
    if (mt && design.textStyle) design.textStyle.marginTop = parseFloat(mt);
    const mr = extractValue('.text', 'margin-right');
    if (mr && design.textStyle) design.textStyle.marginRight = parseFloat(mr);
    const mb = extractValue('.text', 'margin-bottom');
    if (mb && design.textStyle) design.textStyle.marginBottom = parseFloat(mb);
    const ml = extractValue('.text', 'margin-left');
    if (ml && design.textStyle) design.textStyle.marginLeft = parseFloat(ml);

    const margin = extractValue('.text', 'margin');
    if (margin && design.textStyle) {
        const parts = margin.split(/\s+/).map(p => parseFloat(p) || 0);
        if (parts.length === 1) {
            design.textStyle.marginTop = design.textStyle.marginRight = design.textStyle.marginBottom = design.textStyle.marginLeft = parts[0];
        } else if (parts.length === 2) {
            design.textStyle.marginTop = design.textStyle.marginBottom = parts[0];
            design.textStyle.marginRight = design.textStyle.marginLeft = parts[1];
        } else if (parts.length === 3) {
            design.textStyle.marginTop = parts[0];
            design.textStyle.marginRight = design.textStyle.marginLeft = parts[1];
            design.textStyle.marginBottom = parts[2];
        } else if (parts.length >= 4) {
            design.textStyle.marginTop = parts[0];
            design.textStyle.marginRight = parts[1];
            design.textStyle.marginBottom = parts[2];
            design.textStyle.marginLeft = parts[3];
        }
    }

    const flexAlign = extractValue(boxSelectors, 'align-items');
    if (flexAlign) design.white.flexAlign = flexAlign;
    const flexJustify = extractValue(boxSelectors, 'justify-content');
    if (flexJustify) design.white.flexJustify = flexJustify;
    const gap = extractValue(boxSelectors, 'gap');
    if (gap) design.white.flexGap = parseFloat(gap);

    const parseText = (sel, obj) => {
        let family = extractValue(sel, 'font-family');
        if (family) { 
            family = family.replace(/!important/g, '').replace(/['"]/g, '').trim();
            obj.fontfamily = family; 
            if (manualFonts && !manualFonts.includes(family)) manualFonts.push(family); 
        }
        const size = extractValue(sel, 'font-size');
        if (size) obj.fontsize = parseFloat(size);
        const color = extractValue(sel, 'color');
        if (color) obj.color = color;
        const weight = extractValue(sel, 'font-weight');
        if (weight) obj.fontweight = weight;
        const style = extractValue(sel, 'font-style');
        if (style) obj.italic = (style === 'italic');
        const transform = extractValue(sel, 'text-transform');
        if (transform) obj.texttransform = transform;
        const variant = extractValue(sel, 'font-variant');
        if (variant) obj.fontvariant = variant;
        const bg = extractValue(sel, 'background-color') || extractValue(sel, 'background');
        if (bg) obj.backgroundColor = bg;
        const rad = extractValue(sel, 'border-radius');
        if (rad) obj.borderRadius = parseFloat(rad);

        const bS = extractValue(sel, 'border-style');
        if (bS) obj.borderStyle = bS;
        const bW = extractValue(sel, 'border-width');
        if (bW) obj.borderWidth = parseFloat(bW);
        const bC = extractValue(sel, 'border-color');
        if (bC) obj.borderColor = bC;

        const bComb = extractValue(sel, 'border');
        if (bComb) {
            const parts = bComb.split(' ');
            if (parts.length >= 3) {
                obj.borderWidth = parseFloat(parts[0]);
                obj.borderStyle = parts[1];
                obj.borderColor = parts[2];
            }
        }

        const margin = extractValue(sel, 'margin');
        if (margin) {
            const parts = margin.split(/\s+/).map(p => parseFloat(p) || 0);
            if (parts.length === 1) {
                obj.marginTop = obj.marginRight = obj.marginBottom = obj.marginLeft = parts[0];
            } else if (parts.length === 2) {
                obj.marginTop = obj.marginBottom = parts[0];
                obj.marginRight = obj.marginLeft = parts[1];
            } else if (parts.length === 3) {
                obj.marginTop = parts[0];
                obj.marginRight = obj.marginLeft = parts[1];
                obj.marginBottom = parts[2];
            } else if (parts.length >= 4) {
                obj.marginTop = parts[0];
                obj.marginRight = parts[1];
                obj.marginBottom = parts[2];
                obj.marginLeft = parts[3];
            }
        }
        // Direct single margin parsing (higher priority for !important values in migration)
        const mt = extractValue(sel, 'margin-top'); if (mt) obj.marginTop = parseFloat(mt);
        const mr = extractValue(sel, 'margin-right'); if (mr) obj.marginRight = parseFloat(mr);
        const mb = extractValue(sel, 'margin-bottom'); if (mb) obj.marginBottom = parseFloat(mb);
        const ml = extractValue(sel, 'margin-left'); if (ml) obj.marginLeft = parseFloat(ml);

        const padding = extractValue(sel, 'padding');
        if (padding) {
            const parts = padding.split(/\s+/).map(p => parseFloat(p) || 0);
            if (parts.length === 1) {
                obj.paddingTop = obj.paddingRight = obj.paddingBottom = obj.paddingLeft = parts[0];
            } else if (parts.length === 2) {
                obj.paddingTop = obj.paddingBottom = parts[0];
                obj.paddingRight = obj.paddingLeft = parts[1];
            } else if (parts.length === 3) {
                obj.paddingTop = parts[0];
                obj.paddingRight = obj.paddingLeft = parts[1];
                obj.paddingBottom = parts[2];
            } else if (parts.length >= 4) {
                obj.paddingTop = parts[0];
                obj.paddingRight = parts[1];
                obj.paddingBottom = parts[2];
                obj.paddingLeft = parts[3];
            }
        }
    };
    if (design.h1) parseText('h1', design.h1);
    if (design.h2) parseText('h2', design.h2);

    const parseImg = (sel, obj) => {
        if (!obj) return;
        const h = extractValue(sel, 'height');
        if (h) obj.height = parseFloat(h);
        const w = extractValue(sel, 'width');
        if (w) obj.width = parseFloat(w);
        const r = extractValue(sel, 'border-radius');
        if (r) obj.radius = parseFloat(r);
        const o = extractValue(sel, 'opacity');
        if (o) obj.opacity = parseFloat(o);
        const ml = extractValue(sel, 'margin-left');
        if (ml) obj.marginLeft = parseFloat(ml);
        const mr = extractValue(sel, 'margin-right');
        if (mr) obj.marginRight = parseFloat(mr);
        const p = extractValue(sel, 'position');
        if (p) obj.position = p;
        const x = extractValue(sel, 'left');
        if (x) obj.x = parseFloat(x);
        const y = extractValue(sel, 'top');
        if (y) obj.y = parseFloat(y);
    };
    if (design.logoStyle) parseImg('.logo', design.logoStyle);
    if (design.imageStyle) parseImg('.image', design.imageStyle);
};
