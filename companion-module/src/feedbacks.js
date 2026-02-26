const { combineRgb } = require('@companion-module/base')

module.exports = async function (self) {
	const choices = self.getLowerThirdChoices()
	const defaultId = choices.length > 0 ? choices[0].id : 0

	// Add "Any" option at the beginning for active_state feedback
	const choicesWithAny = [{ id: 0, label: '(Any lower third)' }, ...choices.filter((c) => c.id !== 0)]

	self.setFeedbackDefinitions({
		active_state: {
			name: 'Lower Third Active',
			type: 'boolean',
			label: 'Lower Third Active State',
			description: 'Changes style when a specific lower third is active',
			defaultStyle: {
				bgcolor: combineRgb(0, 200, 0),
				color: combineRgb(255, 255, 255),
			},
			options: [
				{
					id: 'id',
					type: 'dropdown',
					label: 'Lower Third',
					choices: choicesWithAny,
					default: 0,
				},
			],
			callback: (feedback) => {
				const checkId = parseInt(feedback.options.id, 10)
				if (checkId === 0) {
					return self.activeId !== null
				}
				return self.activeId === checkId
			},
		},
		inactive_state: {
			name: 'Lower Third Inactive',
			type: 'boolean',
			label: 'Lower Third Inactive State',
			description: 'Changes style when no lower third is active',
			defaultStyle: {
				bgcolor: combineRgb(200, 0, 0),
				color: combineRgb(255, 255, 255),
			},
			options: [],
			callback: () => {
				return self.activeId === null
			},
		},
		detailed_state: {
			name: 'Detailed Status Color',
			type: 'advanced',
			label: 'Detailed Status Color (Yellow/Green/Red)',
			description: 'Dynamic colors: Yellow (Showing), Green (Active), Red (Hiding)',
			options: [
				{
					id: 'id',
					type: 'dropdown',
					label: 'Lower Third',
					choices: choicesWithAny,
					default: 0,
				},
			],
			callback: (feedback) => {
				const checkId = parseInt(feedback.options.id, 10)
				const index = checkId > 0 ? checkId - 1 : null
				
				// Determine actual ID to check
				let targetId = checkId
				if (checkId === 0) targetId = self.activeId

				if (!targetId && checkId !== 0) return {}

				// Animation status
				const animType = self.animating[targetId - 1]

				if (animType === 'show') {
					return { bgcolor: combineRgb(251, 189, 8), color: combineRgb(0, 0, 0) } // Yellow
				} else if (animType === 'hide') {
					return { bgcolor: combineRgb(219, 40, 40), color: combineRgb(255, 255, 255) } // Red
				} else if (self.activeId === targetId && targetId !== null) {
					return { bgcolor: combineRgb(33, 186, 69), color: combineRgb(255, 255, 255) } // Green
				}

				return {}
			},
		},
	})
}
