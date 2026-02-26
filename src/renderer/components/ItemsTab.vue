<template>
  <div>
    <div class="row">
      <div class="col" style="text-align: right;">
        <button class="ui green labeled icon button" @click="openEditor(null)">
          <i class="plus icon"></i>
          neue Bauchbinde
        </button>
      </div>
    </div>

    <div class="row" style="margin-top:20px;">
      <div class="col">
        <draggable v-model="state.lowerthirds" item-key="name" draggable=".card" class="ui cards" @end="onDragEnd">
          <template #item="{element, index}">
            <div class="card inverted" :class="{ 
                'active-visible': (activeIndex == index && !getAnimationType(index)), 
                'animating-show': getAnimationType(index) === 'show',
                'animating-hide': getAnimationType(index) === 'hide'
            }">
              <div class="content">
                <span class="right floated"><i class="edit icon" @click="openEditor(index)"></i> {{index+1}}</span>
                
                <div class="header">{{element.name}}</div>
                <div class="description">
                  {{element.title}}
                </div>
              </div>
              <div class="ui bottom attached green button" @click="playLowerthird(index)">
                <i class="play icon"></i>
                einblenden
              </div>
            </div>
          </template>
        </draggable>
      </div>        
    </div>
  </div>
</template>

<script setup>
import draggable from 'vuedraggable';
import { state, activeIndex, animatingIndices } from '../store.js';
const ipc = (typeof window !== 'undefined' && window.require) ? window.require('electron').ipcRenderer : null;

const getAnimationType = (idx) => {
    const anim = animatingIndices.value.find(a => a.index === idx);
    return anim ? anim.type : null;
};

const openEditor = (id) => {
    if (ipc) ipc.send('open-entry-editor', id);
};

const playLowerthird = (i) => {
    const item = JSON.parse(JSON.stringify(state.lowerthirds[i]));
    item.id = i + 1;
    if (ipc) ipc.send('show-lowerthird', item);
};

const onDragEnd = () => {
    if (ipc) ipc.send('update-data', JSON.parse(JSON.stringify(state.lowerthirds)));
};
</script>

<style scoped>
.ui.cards > .card.animating-show {
    box-shadow: 0 0 0 3px #fbbd08 !important;
    background-color: rgba(251, 189, 8, 0.15) !important;
}
.ui.cards > .card.active-visible {
    box-shadow: 0 0 0 3px #21ba45 !important;
    background-color: rgba(33, 186, 69, 0.15) !important;
}
.ui.cards > .card.animating-hide {
    box-shadow: 0 0 0 3px #db2828 !important;
    background-color: rgba(219, 40, 40, 0.15) !important;
}
</style>